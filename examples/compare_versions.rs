use gcjson_to_fit::{Duration, Intensity, Sport, Step, Target, Workout, WorkoutStep};

fn main() -> anyhow::Result<()> {
    // Create the same test workout
    let workout = Workout {
        name: "Comparison Test".to_string(),
        description: Some("Comparing v1 and v2 implementations".to_string()),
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
                iterations: 3,
                skip_last_rest_step: true,
                smart_repeat: false,
                steps: vec![
                    WorkoutStep::Single(Step {
                        id: 2,
                        description: Some("Work".to_string()),
                        duration: Duration::TimeSecs(60),
                        intensity: Intensity::Active,
                        target: Target::Hr { low: 150, high: 170 },
                    }),
                    WorkoutStep::Single(Step {
                        id: 3,
                        description: Some("Rest".to_string()),
                        duration: Duration::TimeSecs(30),
                        intensity: Intensity::Rest,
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

    // Generate with original implementation
    println!("=== Original Implementation (to_fit) ===");
    let fit_v1 = gcjson_to_fit::to_fit::workout_to_fit(&workout)?;
    let path_v1 = "compare_v1.fit";
    fit_v1.write(path_v1)?;
    let size_v1 = std::fs::metadata(path_v1)?.len();
    println!("✓ Messages: {}, File size: {} bytes", fit_v1.data.len(), size_v1);

    // Generate with new implementation
    println!("\n=== New Implementation (to_fit_v2) ===");
    let fit_v2 = gcjson_to_fit::to_fit_v2::workout_to_fit(&workout)?;
    let path_v2 = "compare_v2.fit";
    fit_v2.write(path_v2)?;
    let size_v2 = std::fs::metadata(path_v2)?.len();
    println!("✓ Messages: {}, File size: {} bytes", fit_v2.data.len(), size_v2);

    // Compare
    println!("\n=== Comparison ===");
    println!("Message count: v1={}, v2={}", fit_v1.data.len(), fit_v2.data.len());
    println!("File size: v1={} bytes, v2={} bytes", size_v1, size_v2);

    if fit_v1.data.len() == fit_v2.data.len() {
        println!("✓ Same number of messages");
    } else {
        println!("⚠ Different number of messages");
    }

    if size_v1 == size_v2 {
        println!("✓ Same file size");
    } else {
        let diff = (size_v2 as i64) - (size_v1 as i64);
        println!("⚠ File size differs by {} bytes", diff);
    }

    println!("\n=== Key Improvements in v2 ===");
    println!("• Uses fit-profile-parser types for type safety");
    println!("• Eliminates hardcoded strings like \"workout\", \"running\", etc.");
    println!("• Uses numeric enum values directly (e.g., Sport::Running = 1)");
    println!("• Field numbers are now named constants (e.g., FIELD_WORKOUT_SPORT = 4)");
    println!("• Base types use FitBaseType enum (e.g., FitBaseType::Enum as u8)");
    println!("• Message numbers from MesgNum enum (e.g., MesgNum::Workout = 26)");

    Ok(())
}
