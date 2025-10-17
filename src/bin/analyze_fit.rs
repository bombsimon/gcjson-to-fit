use fit_rust::protocol::FitMessage;

fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <fit-file>", args[0]);
        std::process::exit(1);
    }

    let file_data = std::fs::read(&args[1])?;
    let fit = fit_rust::Fit::read(file_data)?;

    println!("Total messages: {}", fit.data.len());
    println!("\nMessage breakdown:");

    let mut definition_count = 0;
    let mut file_id_count = 0;
    let mut file_creator_count = 0;
    let mut workout_count = 0;
    let mut workout_step_count = 0;
    let mut other_count = 0;

    for msg in &fit.data {
        match msg {
            FitMessage::Definition(_) => definition_count += 1,
            FitMessage::Data(data) => match data.data.message_type {
                fit_rust::protocol::message_type::MessageType::FileId => file_id_count += 1,
                fit_rust::protocol::message_type::MessageType::FileCreator => {
                    file_creator_count += 1
                }
                fit_rust::protocol::message_type::MessageType::Workout => workout_count += 1,
                fit_rust::protocol::message_type::MessageType::WorkoutStep => {
                    workout_step_count += 1
                }
                _ => {
                    other_count += 1;
                    println!("  Other message type: {:?}", data.data.message_type);
                }
            },
        }
    }

    println!("  Definition messages: {}", definition_count);
    println!("  FileId messages: {}", file_id_count);
    println!("  FileCreator messages: {}", file_creator_count);
    println!("  Workout messages: {}", workout_count);
    println!("  WorkoutStep messages: {}", workout_step_count);
    println!("  Other messages: {}", other_count);
    println!("\nDetailed message sequence:");

    for (i, msg) in fit.data.iter().enumerate() {
        match msg {
            FitMessage::Definition(def) => {
                println!(
                    "  {}: Definition (local_num={}, global_msg_num={})",
                    i, def.header.local_num, def.data.global_message_number
                );
            }
            FitMessage::Data(data) => {
                println!(
                    "  {}: Data {:?} (local_num={})",
                    i, data.data.message_type, data.header.local_num
                );
            }
        }
    }

    Ok(())
}
