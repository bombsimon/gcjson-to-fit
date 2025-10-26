use crate::{Duration, Intensity, Sport, Target, Workout, WorkoutStep, fit_builder::FitMessageBuilder};

use fit_profile_parser::profile::messages;
use fit_rust::Fit;
use fit_rust::protocol::{
    FitHeader, FitMessage, message_type::MessageType, value::Value,
};

// Import profile types for type-safe constants
use fit_profile_parser::profile::types::{
    File as FitFile, Intensity as FitIntensity, Manufacturer, MesgNum,
    Sport as FitSport, SubSport, WktStepDuration, WktStepTarget,
};

// ============================================================================
// Conversion Functions
// ============================================================================

/// Convert Sport to FIT numeric value
fn sport_to_fit(sport: &Sport) -> u8 {
    match sport {
        Sport::Running => FitSport::Running as u8,   // 1
        Sport::Cycling => FitSport::Cycling as u8,   // 2
        Sport::Swimming => FitSport::Swimming as u8, // 5
        Sport::Strength => FitSport::Training as u8, // 10
        Sport::Other => FitSport::Generic as u8,     // 0
    }
}

/// Convert Intensity to FIT numeric value
fn intensity_to_fit(intensity: &Intensity) -> u8 {
    match intensity {
        Intensity::Warmup => FitIntensity::Warmup as u8, // 2
        Intensity::Active => FitIntensity::Active as u8, // 0
        Intensity::Recovery => FitIntensity::Recovery as u8, // 4
        Intensity::Rest => FitIntensity::Rest as u8,     // 1
        Intensity::Cooldown => FitIntensity::Cooldown as u8, // 3
    }
}

/// Convert Duration to FIT duration type and value
fn duration_to_fit(duration: &Duration) -> (u8, u32) {
    match duration {
        Duration::TimeSecs(secs) => (WktStepDuration::Time as u8, secs * 1000),
        Duration::DistanceM(m) => (WktStepDuration::Distance as u8, m * 100),
        Duration::Calories(cal) => (WktStepDuration::Calories as u8, *cal),
        Duration::HrAbove(bpm) => (WktStepDuration::HrGreaterThan as u8, *bpm as u32 + 100),
        Duration::HrBelow(bpm) => (WktStepDuration::HrLessThan as u8, *bpm as u32 + 100),
        Duration::Open => (WktStepDuration::Open as u8, 0xFFFFFFFF),
    }
}

/// Convert Target to FIT target type and values
fn target_to_fit(target: &Target) -> (u8, u32, u32, u32) {
    match target {
        Target::Open => (WktStepTarget::Open as u8, 0, 0, 0),
        Target::Hr { low, high } => (
            WktStepTarget::HeartRate as u8,
            0,
            *low as u32 + 100,
            *high as u32 + 100,
        ),
        Target::HrZone { zone } => (
            WktStepTarget::HeartRate as u8,
            *zone,
            0xFFFFFFFF,
            0xFFFFFFFF,
        ),
        Target::Speed { low, high } => (
            WktStepTarget::Speed as u8,
            0,
            (*low * 1000.0) as u32,
            (*high * 1000.0) as u32,
        ),
        Target::Power { low, high } => (
            WktStepTarget::Power as u8,
            0,
            *low as u32 + 1000,
            *high as u32 + 1000,
        ),
        Target::PowerZone { zone } => (WktStepTarget::Power as u8, *zone, 0xFFFFFFFF, 0xFFFFFFFF),
        Target::Cadence { low, high } => (
            WktStepTarget::Cadence as u8,
            0,
            *low as u32 / 2,
            *high as u32 / 2,
        ),
    }
}

pub fn workout_to_fit(workout: &Workout) -> anyhow::Result<Fit> {
    let mut messages = Vec::new();

    // 1. FileId message
    messages.extend(create_file_id_messages()?);

    // 2. FileCreator message
    messages.extend(create_file_creator_messages()?);

    // 3. Workout message
    messages.extend(create_workout_messages(workout)?);

    // 4. WorkoutStep messages
    messages.extend(create_workout_step_messages(&workout.steps)?);

    // Build FIT file
    let header = FitHeader {
        header_size: 14,
        protocol_version: 16,
        profile_version: 2152,
        data_size: 0, // Will be calculated by fit-rust when writing
        data_type: ".FIT".to_string(),
        crc: Some(0), // Will be calculated by fit-rust when writing
    };

    Ok(Fit {
        header,
        data: messages,
    })
}

// ============================================================================
// FileId Message
// ============================================================================

fn create_file_id_messages() -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();
    let (def_msg, data_msg) = crate::fit_builder::FitMessageBuilder::new()
        .field(&messages::FileId::Type, Value::U8(FitFile::Workout as u8))
        .field(
            &messages::FileId::Manufacturer,
            Value::U16(Manufacturer::Garmin as u16),
        )
        .field(&messages::FileId::Product, Value::U16(65534))
        .field(
            &messages::FileId::TimeCreated,
            Value::Time(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_secs() as u32,
            ),
        )
        .field(&messages::FileId::SerialNumber, Value::U32(0))
        .build(MessageType::FileId, 0);

    messages.push(def_msg);
    messages.push(data_msg);

    Ok(messages)
}

// ============================================================================
// FileCreator Message
// ============================================================================

fn create_file_creator_messages() -> anyhow::Result<Vec<FitMessage>> {
    let (def_msg, data_msg) = FitMessageBuilder::new()
        .field(&messages::FileCreator::HardwareVersion, Value::U8(0))
        .field(&messages::FileCreator::SoftwareVersion, Value::U16(100))
        .build(MessageType::FileCreator, 0);

    Ok(vec![def_msg, data_msg])
}

// ============================================================================
// Workout Message
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum StepDefType {
    StandardWithoutName,
    StandardWithName,
    Repeat,
}

fn create_workout_messages(workout: &Workout) -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();
    let mut last_def = None;

    // Count total steps
    let (flattened_count, message_count) = count_steps(&workout.steps);

    // Prepare workout name (null-terminated, padded to 32 bytes)
    let mut name_bytes = workout.name.as_bytes().to_vec();
    name_bytes.push(0); // null terminator
    name_bytes.resize(32, 0);
    let name_str = String::from_utf8_lossy(&name_bytes).to_string();

    let (def_msg, data_msg) = FitMessageBuilder::new()
        .field(&messages::Workout::WktName, Value::String(name_str))
        .field(&messages::Workout::PoolLength, Value::U32(0))
        .field(&messages::Workout::PoolLengthUnit, Value::U8(1))
        .field(&messages::Workout::UnknownField23, Value::U8(0))
        .field(&messages::Workout::UnknownField21, Value::U32(0))
        .field(&messages::Workout::UnknownField24, Value::U8(0))
        .field(&messages::Workout::UnknownField22, Value::U32(0))
        .field(&messages::Workout::Sport, Value::U8(sport_to_fit(&workout.sport)))
        .field(&messages::Workout::SubSport, Value::U8(SubSport::Generic as u8))
        .field(&messages::Workout::Capabilities, Value::U32(flattened_count as u32))
        .field(&messages::Workout::NumValidSteps, Value::U16(message_count))
        .field(&messages::Workout::MessageIndex, Value::U16(0))
        .build(MessageType::Workout, 0);

    messages.push(def_msg);
    messages.push(data_msg);

    // Emit workout description MemoGlob AFTER workout message (if present)
    if let Some(desc) = &workout.description {
        emit_memo_glob(
            desc,
            MesgNum::Workout as u16,
            0,
            &mut messages,
            &mut last_def,
        )?;
    }

    Ok(messages)
}

// ============================================================================
// WorkoutStep Messages
// ============================================================================

fn create_workout_step_messages(steps: &[WorkoutStep]) -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();
    let mut message_index = 0u16;
    let mut last_def = None;

    emit_steps(steps, &mut messages, &mut message_index, &mut last_def)?;

    Ok(messages)
}

fn emit_steps(
    steps: &[WorkoutStep],
    messages: &mut Vec<FitMessage>,
    message_index: &mut u16,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    for step in steps {
        match step {
            WorkoutStep::Single(s) => {
                let step_index = *message_index;
                *message_index += 1;
                emit_single_step(s, messages, step_index, last_def)?;
            }
            WorkoutStep::Repeat {
                iterations,
                steps: child_steps,
                skip_last_rest_step,
                smart_repeat: _,
            } => {
                let first_child_index = *message_index;
                emit_steps(child_steps, messages, message_index, last_def)?;
                let repeat_index = *message_index;
                *message_index += 1;
                emit_repeat_step(
                    *iterations,
                    first_child_index,
                    repeat_index,
                    *skip_last_rest_step,
                    messages,
                    last_def,
                )?;
            }
        }
    }

    Ok(())
}

fn emit_memo_glob(
    text: &str,
    parent_msg_num: u16,
    parent_msg_index: u16,
    messages: &mut Vec<FitMessage>,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    // Prepare text as byte array (null-terminated)
    let mut text_bytes = text.as_bytes().to_vec();
    text_bytes.push(0);

    // Field number: 17 for workout description, 8 for step notes
    let field_num = if parent_msg_num == MesgNum::Workout as u16 {
        17
    } else {
        8
    };

    // Note: MemoGlob.Data field size is variable, so we need special handling
    // The builder uses field.size() which returns a default size,
    // but for Data we need the actual text size
    let (def_msg, data_msg) = FitMessageBuilder::new()
        .field(&messages::MemoGlob::PartIndex, Value::U32(0))
        .field(&messages::MemoGlob::MesgNum, Value::U16(parent_msg_num))
        .field(&messages::MemoGlob::ParentIndex, Value::U16(parent_msg_index))
        .field(&messages::MemoGlob::FieldNum, Value::U8(field_num))
        .field(&messages::MemoGlob::Data, Value::ArrU8(text_bytes))
        .build(MessageType::MemoGlob, 0);

    messages.push(def_msg);
    messages.push(data_msg);

    *last_def = None;

    Ok(())
}

fn emit_single_step(
    step: &crate::Step,
    messages: &mut Vec<FitMessage>,
    message_index: u16,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    let has_description = step.description.is_some();

    let needed_def = if has_description {
        StepDefType::StandardWithName
    } else {
        StepDefType::StandardWithoutName
    };

    // Emit MemoGlob first if step has description
    if let Some(desc) = &step.description {
        emit_memo_glob(
            desc,
            MesgNum::WorkoutStep as u16,
            message_index,
            messages,
            last_def,
        )?;
    }

    // Only emit definition if it changed
    let needs_new_def = *last_def != Some(needed_def);

    // Data message
    let (duration_type, duration_value) = duration_to_fit(&step.duration);
    let (target_type, target_zone, target_low, target_high) = target_to_fit(&step.target);

    let secondary_target_type = if matches!(step.intensity, Intensity::Rest) {
        Value::U8(WktStepTarget::Open as u8)
    } else {
        Value::U8(255)
    };

    // Build the message with builder
    let mut builder = FitMessageBuilder::new()
        .field(&messages::WorkoutStep::MessageIndex, Value::U16(message_index))
        .field(&messages::WorkoutStep::Intensity, Value::U8(intensity_to_fit(&step.intensity)))
        .field(&messages::WorkoutStep::CustomTargetValueLow, Value::U32(target_low))
        .field(&messages::WorkoutStep::CustomTargetValueHigh, Value::U32(target_high))
        .field(&messages::WorkoutStep::TargetValue, Value::U32(target_zone))
        .field(&messages::WorkoutStep::TargetType, Value::U8(target_type))
        .field(&messages::WorkoutStep::SecondaryTargetType, secondary_target_type)
        .field(&messages::WorkoutStep::SecondaryTargetValue, Value::U32(0))
        .field(&messages::WorkoutStep::DurationType, Value::U8(duration_type))
        .field(&messages::WorkoutStep::DurationValue, Value::U32(duration_value));

    // Add WktStepName field if description exists
    if let Some(desc) = &step.description {
        let mut desc_bytes = desc.as_bytes().to_vec();
        desc_bytes.push(0);
        desc_bytes.resize(100, 0);
        let desc_str = String::from_utf8_lossy(&desc_bytes).to_string();
        builder = builder.field(&messages::WorkoutStep::WktStepName, Value::String(desc_str));
    }

    let (def_msg, data_msg) = builder.build(MessageType::WorkoutStep, 0);

    // Only push definition if it changed
    if needs_new_def {
        messages.push(def_msg);
        *last_def = Some(needed_def);
    }

    messages.push(data_msg);

    Ok(())
}

fn emit_repeat_step(
    iterations: u32,
    first_child_index: u16,
    message_index: u16,
    skip_last_rest_step: bool,
    messages: &mut Vec<FitMessage>,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    let needs_new_def = *last_def != Some(StepDefType::Repeat);

    // For repeat steps:
    // - DurationType = RepeatUntilStepsCmplt
    // - DurationValue (field 2) = first_child_index
    // - TargetValue (field 4) = iterations
    // - SkipLastRest (field 18) = skip_last_rest_step
    let (def_msg, data_msg) = FitMessageBuilder::new()
        .field(&messages::WorkoutStep::MessageIndex, Value::U16(message_index))
        .field(&messages::WorkoutStep::DurationType, Value::U8(WktStepDuration::RepeatUntilStepsCmplt as u8))
        .field(&messages::WorkoutStep::DurationValue, Value::U32(first_child_index as u32))
        .field(&messages::WorkoutStep::TargetValue, Value::U32(iterations))
        .field(&messages::WorkoutStep::SkipLastRest, Value::U8(if skip_last_rest_step { 1 } else { 0 }))
        .build(MessageType::WorkoutStep, 0);

    if needs_new_def {
        messages.push(def_msg);
        *last_def = Some(StepDefType::Repeat);
    }

    messages.push(data_msg);

    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

fn count_steps(steps: &[WorkoutStep]) -> (usize, u16) {
    count_steps_internal(steps)
}

fn count_steps_internal(steps: &[WorkoutStep]) -> (usize, u16) {
    let mut flattened = 0;
    let mut messages = 0u16;

    for step in steps {
        match step {
            WorkoutStep::Single(_) => {
                flattened += 1;
                messages += 1;
            }
            WorkoutStep::Repeat {
                iterations,
                steps: child_steps,
                skip_last_rest_step: _,
                smart_repeat: _,
            } => {
                let (child_flat, child_msgs) = count_steps_internal(child_steps);
                flattened += (*iterations as usize) * child_flat;
                messages += 1 + child_msgs;
            }
        }
    }

    (flattened, messages)
}
