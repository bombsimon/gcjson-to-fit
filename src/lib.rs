pub mod fit_builder;
pub mod to_fit;
pub mod to_fit_v2;

use serde::Deserialize;

#[derive(Debug, Clone)]
pub enum Sport {
    Running,
    Cycling,
    Swimming,
    Strength,
    Other,
}

#[derive(Debug, Clone)]
pub enum Duration {
    TimeSecs(u32),
    DistanceM(u32),
    Calories(u32),
    HrAbove(u16),
    HrBelow(u16),
    Open,
}

#[derive(Debug, Clone)]
pub enum Intensity {
    Warmup,
    Active,
    Recovery,
    Rest,
    Cooldown,
}

#[derive(Debug, Clone)]
pub enum Target {
    Open,
    Hr { low: u16, high: u16 },
    HrZone { zone: u32 },
    Speed { low: f32, high: f32 }, // m/s
    Power { low: u16, high: u16 },
    PowerZone { zone: u32 },
    Cadence { low: u16, high: u16 },
}

#[derive(Debug, Clone)]
pub struct Step {
    pub id: u64,
    pub description: Option<String>,
    pub duration: Duration,
    pub intensity: Intensity,
    pub target: Target,
}

#[derive(Debug, Clone)]
pub enum WorkoutStep {
    Single(Step),
    Repeat {
        iterations: u32,
        steps: Vec<WorkoutStep>,
        skip_last_rest_step: bool,
        smart_repeat: bool,
    },
}

#[derive(Debug, Clone)]
pub struct Workout {
    pub name: String,
    pub description: Option<String>,
    pub sport: Sport,
    pub steps: Vec<WorkoutStep>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcWorkout {
    pub workout_name: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub sport_type: Option<GcSportType>,
    pub workout_segments: Option<Vec<GcSegment>>,
    pub workout_steps: Option<Vec<GcStep>>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcSportType {
    pub sport_type_key: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcSegment {
    pub workout_steps: Option<Vec<GcStep>>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcStep {
    // Type discriminator
    #[serde(rename = "type")]
    pub step_type_dto: Option<String>, // "ExecutableStepDTO" or "RepeatGroupDTO"

    // Basic step info
    pub description: Option<String>,
    pub step_id: Option<u64>,
    pub step_order: Option<u32>,
    pub child_step_id: Option<u64>,

    // Duration-related fields
    pub step_duration_type: Option<String>,
    pub duration_type: Option<String>,
    pub duration_value: Option<f64>,
    pub end_condition_value: Option<f64>,
    pub end_condition: Option<GcEndCondition>,
    pub preferred_end_condition_unit: Option<GcUnit>,
    pub end_condition_compare: Option<String>,
    pub end_condition_zone: Option<String>,

    // Step type/intensity
    pub intensity: Option<String>,
    pub step_type: Option<GcStepType>,

    // Primary target fields
    pub target_type: Option<GcTargetType>,
    pub custom_target_low: Option<f64>,
    pub custom_target_high: Option<f64>,
    pub target_value_one: Option<f64>,
    pub target_value_two: Option<f64>,
    pub target_value_unit: Option<String>,
    pub zone_number: Option<u32>,

    // Secondary target fields
    pub secondary_target_type: Option<GcTargetType>,
    pub secondary_target_value_one: Option<f64>,
    pub secondary_target_value_two: Option<f64>,
    pub secondary_target_value_unit: Option<String>,
    pub secondary_zone_number: Option<u32>,

    // Swimming-specific fields
    pub stroke_type: Option<GcStrokeType>,

    // Equipment/exercise fields
    pub equipment_type: Option<GcEquipmentType>,
    pub category: Option<String>,
    pub exercise_name: Option<String>,

    // Weight/strength fields
    pub weight_value: Option<f64>,
    pub weight_unit: Option<GcWeightUnit>,

    // Provider/source fields
    pub workout_provider: Option<String>,
    pub provider_exercise_source_id: Option<String>,

    // Repeat-related fields
    pub number_of_iterations: Option<u32>,
    pub skip_last_rest_step: Option<bool>,
    pub smart_repeat: Option<bool>,
    pub workout_steps: Option<Vec<GcStep>>,
    pub child_steps: Option<Vec<GcStep>>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcStepType {
    pub step_type_key: Option<String>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcEndCondition {
    pub condition_type_key: Option<String>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcTargetType {
    pub workout_target_type_key: Option<String>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcStrokeType {
    pub stroke_type_id: Option<u32>,
    pub stroke_type_key: Option<String>,
    pub display_order: Option<u32>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcEquipmentType {
    pub equipment_type_id: Option<u32>,
    pub equipment_type_key: Option<String>,
    pub display_order: Option<u32>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcWeightUnit {
    pub unit_id: Option<u32>,
    pub unit_key: Option<String>,
    pub factor: Option<f64>,
}

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct GcUnit {
    pub unit_id: Option<u32>,
    pub unit_key: Option<String>,
    pub factor: Option<f64>,
}

pub fn parse_workout(json: &str) -> anyhow::Result<Workout> {
    let raw: GcWorkout = serde_json::from_str(json)?;
    let name = raw
        .workout_name
        .or(raw.name)
        .unwrap_or_else(|| "Workout".into());
    let description = raw.description;
    let sport = match raw
        .sport_type
        .and_then(|s| s.sport_type_key)
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "running" => Sport::Running,
        "cycling" => Sport::Cycling,
        "swimming" => Sport::Swimming,
        "strength_training" => Sport::Strength,
        _ => Sport::Other,
    };

    // Parse steps (segments or direct), preserving repeat structure
    let mut steps = Vec::new();

    if let Some(segs) = raw.workout_segments.as_ref() {
        for seg in segs {
            if let Some(ws) = seg.workout_steps.as_ref() {
                for s in ws {
                    match parse_step(s) {
                        Ok(step) => steps.push(step),
                        Err(e) => {
                            eprintln!(
                                "WARNING: Skipping step {}: {}",
                                s.step_order.unwrap_or(0),
                                e
                            );
                        }
                    }
                }
            }
        }
    } else if let Some(ws) = raw.workout_steps.as_ref() {
        for s in ws {
            match parse_step(s) {
                Ok(step) => steps.push(step),
                Err(e) => {
                    eprintln!(
                        "WARNING: Skipping step {}: {}",
                        s.step_order.unwrap_or(0),
                        e
                    );
                }
            }
        }
    }

    Ok(Workout {
        name,
        description,
        sport,
        steps,
    })
}

fn parse_step(s: &GcStep) -> anyhow::Result<WorkoutStep> {
    // Check if this is a repeat step based on step_type or presence of child steps
    let step_type_key = s
        .step_type
        .as_ref()
        .and_then(|st| st.step_type_key.as_deref())
        .unwrap_or("");

    let has_children = s
        .workout_steps
        .as_ref()
        .or(s.child_steps.as_ref())
        .map(|v| !v.is_empty())
        .unwrap_or(false);

    let is_repeat = step_type_key == "repeat" || has_children;

    if is_repeat {
        let iterations = s
            .number_of_iterations
            .or(s.duration_value.map(|v| v.round() as u32))
            .unwrap_or(1)
            .max(1);

        let skip_last_rest_step = s.skip_last_rest_step.unwrap_or(false);
        let smart_repeat = s.smart_repeat.unwrap_or(false);

        let empty_vec = Vec::new();
        let children = s
            .workout_steps
            .as_ref()
            .or(s.child_steps.as_ref())
            .unwrap_or(&empty_vec);

        let mut child_steps = Vec::new();
        for child in children {
            child_steps.push(parse_step(child)?);
        }

        return Ok(WorkoutStep::Repeat {
            iterations,
            steps: child_steps,
            skip_last_rest_step,
            smart_repeat,
        });
    }

    // duration - use endCondition if available
    let duration_type = s
        .end_condition
        .as_ref()
        .and_then(|ec| ec.condition_type_key.as_deref());

    let duration_val = s.end_condition_value.or(s.duration_value);
    let end_condition_compare = s.end_condition_compare.as_deref();

    let duration = match (duration_type, duration_val, end_condition_compare) {
        (Some("time"), Some(val), _) => Duration::TimeSecs(val.round() as u32),
        (Some("distance"), Some(val), _) => Duration::DistanceM(val.round() as u32),
        (Some("lap.button"), _, _) => Duration::Open,
        (Some("calories"), Some(val), _) => Duration::Calories(val.round() as u32),
        (Some("heart.rate"), Some(val), Some("gt")) => Duration::HrAbove(val.round() as u16),
        (Some("heart.rate"), Some(val), Some("lt")) => Duration::HrBelow(val.round() as u16),
        (Some(dt), val, cmp) => {
            anyhow::bail!(
                "Unsupported duration type '{}' with value {:?} and compare {:?}",
                dt,
                val,
                cmp
            );
        }
        (None, _, _) => {
            anyhow::bail!("No duration type specified in step");
        }
    };

    // intensity - use stepType if no explicit intensity
    let intensity_str = s.intensity.as_deref().or(Some(step_type_key));

    let intensity = match intensity_str.map(|s| s.to_lowercase()).as_deref() {
        Some("warmup") => Intensity::Warmup,
        Some("cooldown") => Intensity::Cooldown,
        Some("rest") => Intensity::Rest,
        Some("recovery") => Intensity::Recovery,
        Some("interval") => Intensity::Active,
        Some("other") => Intensity::Active, // "other" step type maps to active
        Some(i) => {
            anyhow::bail!("Unsupported intensity type: '{}'", i);
        }
        None => {
            anyhow::bail!("No intensity type specified in step");
        }
    };

    // target
    let tt = s
        .target_type
        .as_ref()
        .and_then(|t| t.workout_target_type_key.as_deref());

    let zone_num = s.zone_number;

    let target = match tt {
        // No target specified
        None | Some("no.target") => Target::Open,

        // Heart rate targets (use integer values)
        Some("heart.rate" | "heart_rate") => {
            let (lo, hi) = pick_range(s);
            match (lo, hi) {
                (Some(low), Some(high)) => Target::Hr { low, high },
                _ => anyhow::bail!("HR target missing low/high values"),
            }
        }
        Some("heart.rate.zone") => {
            let (lo, hi) = pick_range(s);
            match (lo, hi, zone_num) {
                (Some(low), Some(high), _) => Target::Hr { low, high },
                (None, None, Some(zone)) => Target::HrZone { zone },
                _ => anyhow::bail!("HR zone target incomplete"),
            }
        }

        // Speed/pace targets (preserve f32 precision)
        Some("speed" | "pace" | "pace.zone") => {
            let lo = s.custom_target_low.or(s.target_value_one);
            let hi = s.custom_target_high.or(s.target_value_two);
            match (lo, hi) {
                (Some(low), Some(high)) => Target::Speed {
                    low: low as f32,
                    high: high as f32,
                },
                _ => anyhow::bail!("Speed target missing low/high values"),
            }
        }

        // Power targets (use integer values)
        Some("power" | "power.zone") => {
            let (lo, hi) = pick_range(s);
            match (lo, hi, zone_num) {
                (Some(low), Some(high), _) => Target::Power { low, high },
                (None, None, Some(zone)) => Target::PowerZone { zone },
                _ => anyhow::bail!("Power target incomplete"),
            }
        }

        // Cadence targets (use integer values)
        Some("cadence") => {
            let (lo, hi) = pick_range(s);
            match (lo, hi) {
                (Some(low), Some(high)) => Target::Cadence { low, high },
                _ => anyhow::bail!("Cadence target missing low/high values"),
            }
        }

        // Unknown target type
        Some(t) => {
            anyhow::bail!("Unsupported target type '{}'", t);
        }
    };

    Ok(WorkoutStep::Single(Step {
        id: s.step_id.unwrap_or_default(),
        description: s.description.clone(),
        duration,
        intensity,
        target,
    }))
}

fn pick_range(s: &GcStep) -> (Option<u16>, Option<u16>) {
    // prefer explicit custom, else targetValue*
    let lo = s
        .custom_target_low
        .or(s.target_value_one)
        .map(|x| x.round() as u16);

    let hi = s
        .custom_target_high
        .or(s.target_value_two)
        .map(|x| x.round() as u16);

    (lo, hi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_workout() {
        let json = r#"{
            "workoutName": "Test Workout",
            "sportType": {"sportTypeKey": "running"},
            "workoutSteps": [
                {
                    "type": "ExecutableStepDTO",
                    "stepId": 1,
                    "stepType": {"stepTypeKey": "warmup"},
                    "endCondition": {"conditionTypeKey": "time"},
                    "endConditionValue": 300.0
                }
            ]
        }"#;

        let workout = parse_workout(json).unwrap();
        assert_eq!(workout.name, "Test Workout");
        assert!(matches!(workout.sport, Sport::Running));
        assert_eq!(workout.steps.len(), 1);

        if let WorkoutStep::Single(step) = &workout.steps[0] {
            assert!(matches!(step.intensity, Intensity::Warmup));
            assert!(matches!(step.duration, Duration::TimeSecs(300)));
        } else {
            panic!("Expected Single step");
        }
    }

    #[test]
    fn test_parse_repeat_with_skip() {
        let json = r#"{
            "workoutName": "Repeat Test",
            "workoutSteps": [{
                "type": "RepeatGroupDTO",
                "numberOfIterations": 5,
                "skipLastRestStep": true,
                "workoutSteps": [
                    {
                        "stepType": {"stepTypeKey": "interval"},
                        "endConditionValue": 60.0,
                        "endCondition": {"conditionTypeKey": "time"}
                    },
                    {
                        "stepType": {"stepTypeKey": "recovery"},
                        "endConditionValue": 30.0,
                        "endCondition": {"conditionTypeKey": "time"}
                    }
                ]
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        assert_eq!(workout.steps.len(), 1);

        if let WorkoutStep::Repeat {
            iterations,
            steps,
            skip_last_rest_step,
            smart_repeat,
        } = &workout.steps[0]
        {
            assert_eq!(*iterations, 5);
            assert!(*skip_last_rest_step);
            assert!(!*smart_repeat);
            assert_eq!(steps.len(), 2);

            if let WorkoutStep::Single(step) = &steps[0] {
                assert!(matches!(step.intensity, Intensity::Active));
                assert!(matches!(step.duration, Duration::TimeSecs(60)));
            } else {
                panic!("Expected Single step");
            }

            if let WorkoutStep::Single(step) = &steps[1] {
                assert!(matches!(step.intensity, Intensity::Recovery));
                assert!(matches!(step.duration, Duration::TimeSecs(30)));
            } else {
                panic!("Expected Single step");
            }
        } else {
            panic!("Expected Repeat step");
        }
    }

    #[test]
    fn test_parse_nested_repeats() {
        let json = r#"{
            "workoutName": "Nested Test",
            "workoutSteps": [{
                "type": "RepeatGroupDTO",
                "numberOfIterations": 2,
                "skipLastRestStep": false,
                "workoutSteps": [{
                    "type": "RepeatGroupDTO",
                    "numberOfIterations": 3,
                    "skipLastRestStep": true,
                    "workoutSteps": [
                        {
                            "stepType": {"stepTypeKey": "interval"},
                            "endCondition": {"conditionTypeKey": "time"},
                            "endConditionValue": 30.0
                        }
                    ]
                }]
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        assert_eq!(workout.steps.len(), 1);

        if let WorkoutStep::Repeat {
            iterations,
            steps,
            skip_last_rest_step,
            ..
        } = &workout.steps[0]
        {
            assert_eq!(*iterations, 2);
            assert!(!*skip_last_rest_step);
            assert_eq!(steps.len(), 1);

            if let WorkoutStep::Repeat {
                iterations: inner_iter,
                skip_last_rest_step: inner_skip,
                steps: inner_steps,
                ..
            } = &steps[0]
            {
                assert_eq!(*inner_iter, 3);
                assert!(*inner_skip);
                assert_eq!(inner_steps.len(), 1);
            } else {
                panic!("Expected nested Repeat step");
            }
        } else {
            panic!("Expected Repeat step");
        }
    }

    #[test]
    fn test_parse_open_duration() {
        let json = r#"{
            "workoutName": "Open Test",
            "workoutSteps": [{
                "stepType": {"stepTypeKey": "warmup"},
                "endCondition": {"conditionTypeKey": "lap.button"},
                "endConditionValue": 1000.0
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        if let WorkoutStep::Single(step) = &workout.steps[0] {
            assert!(matches!(step.duration, Duration::Open));
        } else {
            panic!("Expected Single step");
        }
    }

    #[test]
    fn test_parse_distance_duration() {
        let json = r#"{
            "workoutName": "Distance Test",
            "workoutSteps": [{
                "stepType": {"stepTypeKey": "interval"},
                "endCondition": {"conditionTypeKey": "distance"},
                "endConditionValue": 1000.0
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        if let WorkoutStep::Single(step) = &workout.steps[0] {
            assert!(matches!(step.duration, Duration::DistanceM(1000)));
        } else {
            panic!("Expected Single step");
        }
    }

    #[test]
    fn test_parse_heart_rate_target() {
        let json = r#"{
            "workoutName": "HR Test",
            "workoutSteps": [{
                "stepType": {"stepTypeKey": "interval"},
                "endCondition": {"conditionTypeKey": "time"},
                "endConditionValue": 60.0,
                "targetType": {"workoutTargetTypeKey": "heart.rate"},
                "targetValueOne": 120.0,
                "targetValueTwo": 150.0
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        if let WorkoutStep::Single(step) = &workout.steps[0] {
            assert!(matches!(
                step.target,
                Target::Hr {
                    low: 120,
                    high: 150
                }
            ));
        } else {
            panic!("Expected Single step");
        }
    }

    #[test]
    fn test_parse_power_target() {
        let json = r#"{
            "workoutName": "Power Test",
            "workoutSteps": [{
                "stepType": {"stepTypeKey": "interval"},
                "endCondition": {"conditionTypeKey": "time"},
                "endConditionValue": 60.0,
                "targetType": {"workoutTargetTypeKey": "power"},
                "targetValueOne": 200.0,
                "targetValueTwo": 250.0
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        if let WorkoutStep::Single(step) = &workout.steps[0] {
            assert!(matches!(
                step.target,
                Target::Power {
                    low: 200,
                    high: 250
                }
            ));
        } else {
            panic!("Expected Single step");
        }
    }

    #[test]
    fn test_parse_sport_types() {
        let test_cases = vec![
            ("running", Sport::Running),
            ("cycling", Sport::Cycling),
            ("swimming", Sport::Swimming),
            ("strength_training", Sport::Strength),
            ("unknown", Sport::Other),
        ];

        for (sport_key, expected_sport) in test_cases {
            let json = format!(
                r#"{{"workoutName": "Test", "sportType": {{"sportTypeKey": "{}"}}, "workoutSteps": []}}"#,
                sport_key
            );

            let workout = parse_workout(&json).unwrap();
            assert!(
                matches!(&workout.sport, s if std::mem::discriminant(s) == std::mem::discriminant(&expected_sport)),
                "Failed for sport: {}",
                sport_key
            );
        }
    }

    #[test]
    fn test_parse_workout_segments() {
        let json = r#"{
            "workoutName": "Segment Test",
            "workoutSegments": [{
                "workoutSteps": [
                    {
                        "stepType": {"stepTypeKey": "warmup"},
                        "endCondition": {"conditionTypeKey": "time"},
                        "endConditionValue": 300.0
                    },
                    {
                        "stepType": {"stepTypeKey": "cooldown"},
                        "endCondition": {"conditionTypeKey": "time"},
                        "endConditionValue": 300.0
                    }
                ]
            }]
        }"#;

        let workout = parse_workout(json).unwrap();
        assert_eq!(workout.steps.len(), 2);
    }

    #[test]
    fn test_default_workout_name() {
        let json = r#"{"workoutSteps": []}"#;
        let workout = parse_workout(json).unwrap();
        assert_eq!(workout.name, "Workout");
    }
}
