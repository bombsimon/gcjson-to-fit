use fit_rust::protocol::FitMessage;

fn main() -> anyhow::Result<()> {
    let file_data = std::fs::read("all_steps.fit")?;
    let fit = fit_rust::Fit::read(file_data)?;

    println!("Looking for MemoGlob messages and their associated WorkoutSteps:\n");

    for (i, msg) in fit.data.iter().enumerate() {
        if let FitMessage::Data(data) = msg
            && data.data.message_type == fit_rust::protocol::message_type::MessageType::MemoGlob
        {
            println!("Message {}: MemoGlob", i);
            println!("  Values:");

            for value in &data.data.values {
                println!("    Field {}: {:?}", value.field_num, value.value);
            }

            // Look ahead for the next WorkoutStep
            if let Some(FitMessage::Data(next_data)) = fit.data.get(i + 2)
                && next_data.data.message_type
                    == fit_rust::protocol::message_type::MessageType::WorkoutStep
            {
                println!("  Next WorkoutStep (message {}):", i + 2);
                println!("    Values:");
                for value in &next_data.data.values {
                    if value.field_num == 254 || value.field_num == 8 {
                        println!("      Field {}: {:?}", value.field_num, value.value);
                    }
                }
            }

            println!();
        }
    }

    Ok(())
}
