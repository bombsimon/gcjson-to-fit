fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os();
    let _ = args.next();

    let input = args.next().unwrap_or("input.json".into());
    let output = args
        .next()
        .unwrap_or("output.fit".into())
        .to_string_lossy()
        .to_string();

    let json = std::fs::read_to_string(input)?;
    let workout = gcjson_to_fit::parse_workout(&json)?;

    println!("=== Parsed Workout with Repeat Structure Preserved ===");
    println!("Name: {}", workout.name);
    if let Some(desc) = &workout.description {
        println!("Description: {}", desc);
    }
    println!("Sport: {:?}", workout.sport);
    println!("Steps: {} top-level steps\n", workout.steps.len());

    // Print the structure in a readable format
    print_workout_structure(&workout);

    println!("\n=== Converting to FIT ===");
    let fit = gcjson_to_fit::to_fit::workout_to_fit(&workout)?;
    println!("Generated {} FIT messages", fit.data.len());

    // Write to output file
    fit.write(&output)?;
    println!("Written to {}", output);

    // Read and display the original FIT file for comparison
    println!("\n=== Original FIT File Structure ===");
    let original_file = std::fs::read("fartintervaller.fit")?;
    let original_fit: fit_rust::Fit = fit_rust::Fit::read(original_file)?;
    println!("Original has {} messages total", original_fit.data.len());

    // Count WorkoutStep messages
    let workout_step_count = original_fit
        .data
        .iter()
        .filter(|m| {
            matches!(m, fit_rust::protocol::FitMessage::Data(data)
            if data.data.message_type == fit_rust::protocol::message_type::MessageType::WorkoutStep)
        })
        .count();
    println!("  - {} WorkoutStep messages", workout_step_count);

    println!("\n=== Verification ===");
    // Try to read back what we just wrote
    let output_file = std::fs::read(output)?;
    let output_fit: fit_rust::Fit = fit_rust::Fit::read(output_file)?;
    println!(
        "Successfully read back {} messages from output file!",
        output_fit.data.len()
    );

    Ok(())
}

fn print_workout_structure(workout: &gcjson_to_fit::Workout) {
    for (i, step) in workout.steps.iter().enumerate() {
        print_step(step, 0, i + 1);
    }
}

fn print_step(step: &gcjson_to_fit::WorkoutStep, indent: usize, number: usize) {
    let prefix = "  ".repeat(indent);
    match step {
        gcjson_to_fit::WorkoutStep::Single(s) => {
            let desc_str = if let Some(desc) = &s.description {
                format!(" \"{}\"", desc)
            } else {
                String::new()
            };
            println!(
                "{}{}. {:?} for {:?} (target: {:?}){}",
                prefix, number, s.intensity, s.duration, s.target, desc_str
            );
        }
        gcjson_to_fit::WorkoutStep::Repeat {
            iterations,
            steps,
            skip_last_rest_step,
            smart_repeat,
        } => {
            let mut flags = Vec::new();
            if *skip_last_rest_step {
                flags.push("skip_last_rest");
            }
            if *smart_repeat {
                flags.push("smart_repeat");
            }
            let flags_str = if flags.is_empty() {
                String::new()
            } else {
                format!(" [{}]", flags.join(", "))
            };
            println!(
                "{}{}. Repeat {} times{}:",
                prefix, number, iterations, flags_str
            );
            for (i, child) in steps.iter().enumerate() {
                print_step(child, indent + 1, i + 1);
            }
        }
    }
}
