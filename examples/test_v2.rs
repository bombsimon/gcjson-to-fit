use gcjson_to_fit::{Duration, Intensity, Sport, Step, Target, Workout, WorkoutStep};

fn main() -> anyhow::Result<()> {
    // Create a simple test workout
    let workout = Workout {
        name: "Test Workout V2".to_string(),
        description: Some("Testing fit-profile-parser integration".to_string()),
        sport: Sport::Running,
        steps: vec![
            WorkoutStep::Single(Step {
                id: 1,
                description: Some("Warmup".to_string()),
                duration: Duration::TimeSecs(300),
                intensity: Intensity::Warmup,
                target: Target::Open,
            }),
            WorkoutStep::Repeat {
                iterations: 5,
                skip_last_rest_step: true,
                smart_repeat: false,
                steps: vec![
                    WorkoutStep::Single(Step {
                        id: 2,
                        description: Some("Work interval".to_string()),
                        duration: Duration::TimeSecs(60),
                        intensity: Intensity::Active,
                        target: Target::Hr {
                            low: 150,
                            high: 170,
                        },
                    }),
                    WorkoutStep::Single(Step {
                        id: 3,
                        description: Some("Recovery".to_string()),
                        duration: Duration::TimeSecs(30),
                        intensity: Intensity::Recovery,
                        target: Target::Open,
                    }),
                ],
            },
            WorkoutStep::Single(Step {
                id: 4,
                description: Some("Cooldown".to_string()),
                duration: Duration::TimeSecs(300),
                intensity: Intensity::Cooldown,
                target: Target::Open,
            }),
        ],
    };

    // Generate FIT file using v2 implementation
    println!("Generating FIT file using to_fit_v2...");
    let fit = gcjson_to_fit::to_fit_v2::workout_to_fit(&workout)?;
    show_fit(fit)?;

    println!("\n\n");

    // Generate FIT file using v1 implementation
    println!("Generating FIT file using to_fit_v1...");
    let fit = gcjson_to_fit::to_fit::workout_to_fit(&workout)?;
    show_fit(fit)?;

    Ok(())
}

fn show_fit(fit: fit_rust::Fit) -> anyhow::Result<()> {
    println!("✓ FIT structure created successfully!");
    println!("  Header size: {}", fit.header.header_size);
    println!("  Protocol version: {}", fit.header.protocol_version);
    println!("  Profile version: {}", fit.header.profile_version);
    println!("  Number of messages: {}", fit.data.len());

    // Write to file
    let output_path = "test_workout_v2.fit";
    println!("\nWriting to {}...", output_path);
    fit.write(output_path)?;
    println!("✓ FIT file written successfully!");

    // Show file size
    let metadata = std::fs::metadata(output_path)?;
    println!("  File size: {} bytes", metadata.len());

    Ok(())
}
