use fit_rust::Fit;
use fit_rust::protocol::{FitMessage, message_type::MessageType};

fn main() -> anyhow::Result<()> {
    let file_path = std::env::args().nth(1).unwrap_or("example.fit".into());
    let data = std::fs::read(file_path)?;
    let fit = Fit::read(data)?;

    println!("=== All WorkoutStep Messages ===\n");

    for (i, msg) in fit.data.iter().enumerate() {
        match msg {
            FitMessage::Data(data_msg)
                if data_msg.data.message_type == MessageType::WorkoutStep =>
            {
                println!("Message {}: WorkoutStep", i);
                for field in &data_msg.data.values {
                    println!("  Field {}: {:?}", field.field_num, field.value);
                }
                println!();
            }
            _ => {}
        }
    }

    Ok(())
}
