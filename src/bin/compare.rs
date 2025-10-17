use fit_rust::Fit;
use fit_rust::protocol::{FitMessage, message_type::MessageType};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os();
    let _ = args.next();

    let original_file = args.next().unwrap_or("original.fit".into());
    let generated_file = args.next().unwrap_or("generated.fit".into());

    let original = Fit::read(std::fs::read(original_file)?)?;
    let generated = Fit::read(std::fs::read(generated_file)?)?;

    println!("Original: {} messages", original.data.len());
    println!("Generated: {} messages", generated.data.len());
    println!();

    let max_len = original.data.len().max(generated.data.len());

    for i in 0..max_len {
        let orig_msg = original.data.get(i);
        let gen_msg = generated.data.get(i);

        match (orig_msg, gen_msg) {
            (Some(o), Some(g)) => {
                let orig_type = get_message_type(o);
                let gen_type = get_message_type(g);

                if orig_type != gen_type || !messages_match(o, g) {
                    println!("❌ Message {}: DIFFERS", i);
                    println!("  Original:  {}", describe_message(o));
                    println!("  Generated: {}", describe_message(g));
                    println!();
                } else {
                    println!("✓ Message {}: {} matches", i, orig_type);
                }
            }
            (Some(o), None) => {
                println!("❌ Message {}: MISSING in generated", i);
                println!("  Original: {}", describe_message(o));
                println!();
            }
            (None, Some(g)) => {
                println!("❌ Message {}: EXTRA in generated", i);
                println!("  Generated: {}", describe_message(g));
                println!();
            }
            (None, None) => break,
        }
    }

    Ok(())
}

fn get_message_type(msg: &FitMessage) -> &str {
    match msg {
        FitMessage::Definition(d) => match d.data.global_message_number {
            0 => "Definition(FileId)",
            49 => "Definition(FileCreator)",
            26 => "Definition(Workout)",
            27 => "Definition(WorkoutStep)",
            _ => "Definition(Unknown)",
        },
        FitMessage::Data(d) => match d.data.message_type {
            MessageType::FileId => "Data(FileId)",
            MessageType::FileCreator => "Data(FileCreator)",
            MessageType::Workout => "Data(Workout)",
            MessageType::WorkoutStep => "Data(WorkoutStep)",
            _ => "Data(Unknown)",
        },
    }
}

fn describe_message(msg: &FitMessage) -> String {
    match msg {
        FitMessage::Definition(d) => {
            format!(
                "Definition({}, {} fields)",
                d.data.global_message_number, d.data.num_fields
            )
        }
        FitMessage::Data(d) => {
            let msg_type = format!("{:?}", d.data.message_type);
            if d.data.message_type == MessageType::WorkoutStep {
                // Try to extract key fields
                let mut info = Vec::new();
                for field in &d.data.values {
                    match field.field_num {
                        254 => info.push(format!("idx={:?}", field.value)),
                        1 => info.push(format!("dur_type={:?}", field.value)),
                        2 => info.push(format!("dur_val={:?}", field.value)),
                        4 => info.push(format!("target_val={:?}", field.value)),
                        7 => info.push(format!("intensity={:?}", field.value)),
                        _ => {}
                    }
                }
                format!("Data({}) [{}]", msg_type, info.join(", "))
            } else {
                format!("Data({})", msg_type)
            }
        }
    }
}

fn messages_match(m1: &FitMessage, m2: &FitMessage) -> bool {
    match (m1, m2) {
        (FitMessage::Definition(d1), FitMessage::Definition(d2)) => {
            d1.data.global_message_number == d2.data.global_message_number
                && d1.data.num_fields == d2.data.num_fields
        }
        (FitMessage::Data(d1), FitMessage::Data(d2)) => {
            if d1.data.message_type != d2.data.message_type {
                return false;
            }

            // For WorkoutStep, compare key fields
            if d1.data.message_type == MessageType::WorkoutStep {
                for field in &d1.data.values {
                    if let Some(f2) = d2
                        .data
                        .values
                        .iter()
                        .find(|f| f.field_num == field.field_num)
                    {
                        if format!("{:?}", field.value) != format!("{:?}", f2.value) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                true
            } else {
                true // For other message types, just check type matches
            }
        }
        _ => false,
    }
}
