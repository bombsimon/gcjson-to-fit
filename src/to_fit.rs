use crate::{Duration, Intensity, Sport, Target, Workout, WorkoutStep};

use fit_profile_parser::profile::messages;
use fit_rust::Fit;
use fit_rust::protocol::{
    DataMessage, DefinitionMessage, FieldDefinition, FitDataMessage, FitDefinitionMessage,
    FitHeader, FitMessage, FitMessageHeader, data_field::DataField, message_type::MessageType,
    value::Value,
};

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum BaseType {
    Enum = 0,
    Uint8 = 2,
    Uint16 = 4,
    Uint32 = 6,
    String = 7,
    Uint32z = 12,
    Byte = 13,
}

impl BaseType {
    fn as_u8(&self) -> u8 {
        *self as u8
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

fn create_file_id_messages() -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();

    // Definition message for FileId
    let def_msg = FitMessage::Definition(FitDefinitionMessage {
        header: FitMessageHeader::new(true, 0), // definition=true, local_num=0
        data: DefinitionMessage::new(
            false, // is_big: false = little endian
            5,     // num_fields
            vec![
                FieldDefinition::new(0, 1, true, BaseType::Enum.as_u8()), // type: enum
                FieldDefinition::new(1, 2, true, BaseType::Uint16.as_u8()), // manufacturer: U16
                FieldDefinition::new(2, 2, true, BaseType::Uint16.as_u8()), // product: U16
                FieldDefinition::new(4, 4, true, BaseType::Uint32.as_u8()), // time_created: U32
                FieldDefinition::new(3, 4, true, BaseType::Uint32z.as_u8()), // serial_number: U32Z
            ],
            MessageType::FileId,
        ),
    });
    messages.push(def_msg);

    // Data message for FileId
    let data_msg = FitMessage::Data(FitDataMessage {
        header: FitMessageHeader::new(false, 0), // definition=false, local_num=0
        data: DataMessage {
            message_type: MessageType::FileId,
            values: vec![
                DataField::new(0, Value::Enum("workout")),
                DataField::new(1, Value::Enum("garmin")),
                DataField::new(2, Value::U16(65534)),
                DataField::new(
                    4,
                    Value::Time(
                        std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)?
                            .as_secs() as u32,
                    ),
                ),
                DataField::new(3, Value::U32(0)), // serial_number
            ],
        },
    });
    messages.push(data_msg);

    Ok(messages)
}

fn create_file_creator_messages() -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();

    // Definition message for FileCreator
    let def_msg = FitMessage::Definition(FitDefinitionMessage {
        header: FitMessageHeader::new(true, 0),
        data: DefinitionMessage::new(
            false, // is_big: false = little endian
            2,     // num_fields
            vec![
                FieldDefinition::new(1, 1, true, BaseType::Uint8.as_u8()), // hardware_version: U8
                FieldDefinition::new(0, 2, true, BaseType::Uint16.as_u8()), // software_version: U16
            ],
            MessageType::FileCreator,
        ),
    });
    messages.push(def_msg);

    // Data message for FileCreator
    let data_msg = FitMessage::Data(FitDataMessage {
        header: FitMessageHeader::new(false, 0),
        data: DataMessage {
            message_type: MessageType::FileCreator,
            values: vec![
                DataField::new(1, Value::U8(0)),
                DataField::new(
                    0,
                    Value::U16(100), // version 1.00
                ),
            ],
        },
    });
    messages.push(data_msg);

    Ok(messages)
}

fn create_workout_messages(workout: &Workout) -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();
    let mut last_def = None;

    // Count total steps (flattened for FIT capabilities field)
    let (flattened_count, message_count) = count_steps(&workout.steps);

    // Definition message for Workout
    let def_msg = FitMessage::Definition(FitDefinitionMessage {
        header: FitMessageHeader::new(true, 0),
        data: DefinitionMessage::new(
            false, // is_big: false = little endian
            12,    // num_fields
            vec![
                FieldDefinition::new(8, 32, true, BaseType::String.as_u8()), // wkt_name: string
                FieldDefinition::new(10, 4, true, BaseType::Uint32.as_u8()), // pool_length: U32
                FieldDefinition::new(9, 1, true, BaseType::Enum.as_u8()), // pool_length_unit: enum
                FieldDefinition::new(23, 1, true, BaseType::Enum.as_u8()), // unknown: enum
                FieldDefinition::new(21, 4, true, BaseType::Uint32.as_u8()), // unknown: U32
                FieldDefinition::new(24, 1, true, BaseType::Enum.as_u8()), // unknown: enum
                FieldDefinition::new(22, 4, true, BaseType::Uint32.as_u8()), // unknown: U32
                FieldDefinition::new(4, 1, true, BaseType::Enum.as_u8()), // sport: enum
                FieldDefinition::new(11, 1, true, BaseType::Enum.as_u8()), // sub_sport: enum
                FieldDefinition::new(5, 4, true, BaseType::Uint32z.as_u8()), // capabilities: U32Z
                FieldDefinition::new(6, 2, true, BaseType::Uint16.as_u8()), // num_valid_steps: U16
                FieldDefinition::new(254, 2, true, BaseType::Uint16.as_u8()), // message_index: U16
            ],
            MessageType::Workout,
        ),
    });
    messages.push(def_msg);

    // Prepare workout name (null-terminated, padded to 32 bytes)
    let mut name_bytes = workout.name.as_bytes().to_vec();
    name_bytes.push(0); // null terminator
    name_bytes.resize(32, 0);
    let name_str = String::from_utf8_lossy(&name_bytes).to_string();

    // Data message for Workout
    let sport_str = match workout.sport {
        Sport::Running => "running",
        Sport::Cycling => "cycling",
        Sport::Swimming => "swimming",
        Sport::Strength => "training",
        Sport::Other => "generic",
    };

    let data_msg = FitMessage::Data(FitDataMessage {
        header: FitMessageHeader::new(false, 0),
        data: DataMessage {
            message_type: MessageType::Workout,
            values: vec![
                DataField::new(8, Value::String(name_str)),
                DataField::new(10, Value::U32(0)),
                DataField::new(9, Value::U8(1)),
                DataField::new(23, Value::U8(0)),
                DataField::new(21, Value::U32(0)),
                DataField::new(24, Value::U8(0)),
                DataField::new(22, Value::U32(0)),
                DataField::new(4, Value::Enum(sport_str)),
                DataField::new(11, Value::Enum("generic")),
                DataField::new(5, Value::U32(flattened_count as u32)),
                DataField::new(6, Value::U16(message_count)),
                DataField::new(254, Value::U16(0)),
            ],
        },
    });
    messages.push(data_msg);

    // Emit workout description MemoGlob AFTER workout message (if present)
    if let Some(desc) = &workout.description {
        emit_memo_glob(desc, 26, 0, &mut messages, &mut last_def)?;
    }

    Ok(messages)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum StepDefType {
    StandardWithoutName, // Standard step WITHOUT wkt_step_name field (always has fields 5,6)
    StandardWithName,    // Standard step WITH wkt_step_name field (always has fields 5,6)
    Repeat,              // Repeat group
}

fn create_workout_step_messages(steps: &[WorkoutStep]) -> anyhow::Result<Vec<FitMessage>> {
    let mut messages = Vec::new();
    let mut message_index = 0u16;
    let mut last_def = None; // Track the last definition type we emitted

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
                // The first child index is the NEXT index we'll allocate
                let first_child_index = *message_index;

                // Emit child steps FIRST (they get sequential indices)
                emit_steps(child_steps, messages, message_index, last_def)?;

                // NOW allocate index for the repeat (after all children)
                let repeat_index = *message_index;
                *message_index += 1;

                // Emit the repeat step (appears AFTER children in the file)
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
    parent_msg_num: u16,   // 26 for Workout, 27 for WorkoutStep
    parent_msg_index: u16, // message_index of the parent message
    messages: &mut Vec<FitMessage>,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    // Prepare text as byte array (null-terminated)
    let mut text_bytes = text.as_bytes().to_vec();
    text_bytes.push(0); // null terminator
    let data_size = text_bytes.len();

    // Emit MemoGlob definition (message type 145)
    // Field 4 size must match the actual data size
    let def_msg = FitMessage::Definition(FitDefinitionMessage {
        header: FitMessageHeader::new(true, 0),
        data: DefinitionMessage::new(
            false,
            5, // num_fields
            vec![
                FieldDefinition::new(250, 4, true, BaseType::Uint32.as_u8()), // part_index
                FieldDefinition::new(1, 2, true, BaseType::Uint16.as_u8()), // mesg_num (parent message type)
                FieldDefinition::new(2, 2, true, BaseType::Uint16.as_u8()), // parent_index (message_index of parent)
                FieldDefinition::new(3, 1, true, BaseType::Uint8.as_u8()), // field_num (field in parent)
                FieldDefinition::new(4, data_size as u8, true, BaseType::Byte.as_u8()), // data (variable-sized byte array)
            ],
            MessageType::MemoGlob,
        ),
    });
    messages.push(def_msg);

    // Field 3 value: 17 for workout description (field 17 of Workout message?)
    //                 8 for step description (field 8 of WorkoutStep message)
    let field_num = if parent_msg_num == 26 { 17 } else { 8 };

    let data_msg = FitMessage::Data(FitDataMessage {
        header: FitMessageHeader::new(false, 0),
        data: DataMessage {
            message_type: MessageType::MemoGlob,
            values: vec![
                DataField::new(250, Value::U32(0)),              // timestamp/part
                DataField::new(1, Value::U16(parent_msg_num)),   // parent message type
                DataField::new(2, Value::U16(parent_msg_index)), // parent message_index
                DataField::new(3, Value::U8(field_num)),         // field number reference
                DataField::new(4, Value::ArrU8(text_bytes.clone())), // text data
            ],
        },
    });
    messages.push(data_msg);

    // After MemoGlob, we MUST emit a new WorkoutStep definition because
    // local_num=0 now points to the MemoGlob definition. However, we keep
    // tracking which WorkoutStep definition type was last emitted so we can
    // potentially reuse it if the field structure hasn't changed.
    // We signal this by setting last_def to None.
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

    // Determine which definition type we need (only based on description presence)
    // We always include fields 5 and 6, even if not used (they'll be 0 or 0xFFFFFFFF)
    let needed_def = if has_description {
        StepDefType::StandardWithName
    } else {
        StepDefType::StandardWithoutName
    };

    // If step has a description, emit MemoGlob message first
    if let Some(desc) = &step.description {
        emit_memo_glob(desc, 27, message_index, messages, last_def)?;
    }

    // Emit definition if it changed from the last one
    if *last_def != Some(needed_def) {
        let mut fields = vec![
            FieldDefinition::new(254, 2, true, BaseType::Uint16.as_u8()), // message_index
            FieldDefinition::new(7, 1, true, BaseType::Enum.as_u8()),     // intensity
            FieldDefinition::new(5, 4, true, BaseType::Uint32.as_u8()), // custom_target_value_low (always present)
            FieldDefinition::new(6, 4, true, BaseType::Uint32.as_u8()), // custom_target_value_high (always present)
            FieldDefinition::new(4, 4, true, BaseType::Uint32.as_u8()), // target_value
            FieldDefinition::new(3, 1, true, BaseType::Enum.as_u8()),   // target_type
            FieldDefinition::new(19, 1, true, BaseType::Enum.as_u8()),  // secondary_target_type
            FieldDefinition::new(20, 4, true, BaseType::Uint32.as_u8()), // secondary_target_value
            FieldDefinition::new(1, 1, true, BaseType::Enum.as_u8()),   // duration_type
            FieldDefinition::new(2, 4, true, BaseType::Uint32.as_u8()), // duration_value
        ];

        // Add wkt_step_name field if step has a description
        if has_description {
            fields.push(FieldDefinition::new(8, 100, true, BaseType::String.as_u8())); // wkt_step_name
        }

        let def_msg = FitMessage::Definition(FitDefinitionMessage {
            header: FitMessageHeader::new(true, 0),
            data: DefinitionMessage::new(
                false,
                fields.len() as u8,
                fields,
                MessageType::WorkoutStep,
            ),
        });
        messages.push(def_msg);
        *last_def = Some(needed_def);
    }

    // Data message
    let intensity_str = match step.intensity {
        Intensity::Warmup => "warmup",
        Intensity::Active => "active",
        Intensity::Recovery => "recovery",
        Intensity::Rest => "rest",
        Intensity::Cooldown => "cooldown",
    };

    let (duration_type_str, duration_value) = match step.duration {
        Duration::TimeSecs(secs) => ("time", secs * 1000),
        Duration::DistanceM(m) => ("distance", m * 100),
        Duration::Calories(cal) => ("calories", cal),
        Duration::HrAbove(bpm) => ("hr_greater_than", bpm as u32 + 100), // BPM + 100 (same as target encoding)
        Duration::HrBelow(bpm) => ("hr_less_than", bpm as u32 + 100),
        Duration::Open => ("open", 0xFFFFFFFF),
    };

    let (target_type_str, target_zone, target_low, target_high) = match step.target {
        Target::Open => ("open", 0, 0, 0),
        Target::Hr { low, high } => ("heart_rate", 0, low as u32 + 100, high as u32 + 100), // BPM + 100
        Target::HrZone { zone } => ("heart_rate", zone, 0xFFFFFFFF, 0xFFFFFFFF),
        Target::Speed { low, high } => ("speed", 0, (low * 1000.0) as u32, (high * 1000.0) as u32), // m/s * 1000
        Target::Power { low, high } => ("power", 0, low as u32 + 1000, high as u32 + 1000), // watts + 1000
        Target::PowerZone { zone } => ("power", zone, 0xFFFFFFFF, 0xFFFFFFFF),
        Target::Cadence { low, high } => ("cadence", 0, low as u32 / 2, high as u32 / 2), // RPM / 2 (strides to steps?)
    };

    // Build values list
    let mut values = vec![
        DataField::new(254, Value::U16(message_index)),
        DataField::new(7, Value::Enum(intensity_str)),
        DataField::new(5, Value::U32(target_low)), // Always present (may be 0 or 0xFFFFFFFF)
        DataField::new(6, Value::U32(target_high)), // Always present (may be 0 or 0xFFFFFFFF)
        DataField::new(4, Value::U32(target_zone)),
        DataField::new(3, Value::Enum(target_type_str)),
        DataField::new(
            19,
            if matches!(step.intensity, Intensity::Rest) {
                Value::Enum("open")
            } else {
                Value::U8(255)
            },
        ),
        DataField::new(20, Value::U32(0)),
        DataField::new(1, Value::Enum(duration_type_str)),
        DataField::new(2, Value::U32(duration_value)),
    ];

    // Add wkt_step_name field if step has a description (also in MemoGlob)
    if let Some(desc) = &step.description {
        let mut desc_bytes = desc.as_bytes().to_vec();
        desc_bytes.push(0); // null terminator
        desc_bytes.resize(100, 0); // Pad to 100 bytes
        let desc_str = String::from_utf8_lossy(&desc_bytes).to_string();
        values.push(DataField::new(8, Value::String(desc_str)));
    }

    let data_msg = FitMessage::Data(FitDataMessage {
        header: FitMessageHeader::new(false, 0),
        data: DataMessage {
            message_type: MessageType::WorkoutStep,
            values,
        },
    });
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
    // Emit definition if it changed from the last one
    if *last_def != Some(StepDefType::Repeat) {
        // Definition message for repeat step
        let def_msg = FitMessage::Definition(FitDefinitionMessage {
            header: FitMessageHeader::new(true, 0),
            data: DefinitionMessage::new(
                false, // is_big: false = little endian
                5,     // num_fields
                vec![
                    FieldDefinition::new(254, 2, true, BaseType::Uint16.as_u8()), // message_index: U16
                    FieldDefinition::new(1, 1, true, BaseType::Enum.as_u8()), // duration_type: enum (repeat_until_steps_cmplt)
                    FieldDefinition::new(2, 4, true, BaseType::Uint32.as_u8()), // first_step_index: U32
                    FieldDefinition::new(4, 4, true, BaseType::Uint32.as_u8()), // duration_value: U32 (iterations)
                    FieldDefinition::new(18, 1, true, BaseType::Uint8.as_u8()), // skip_last_rest_step: U8
                ],
                MessageType::WorkoutStep,
            ),
        });
        messages.push(def_msg);
        *last_def = Some(StepDefType::Repeat);
    }

    // Data message for repeat step
    let data_msg = FitMessage::Data(FitDataMessage {
        header: FitMessageHeader::new(false, 0),
        data: DataMessage {
            message_type: MessageType::WorkoutStep,
            values: vec![
                DataField::new(254, Value::U16(message_index)),
                DataField::new(1, Value::Enum("repeat_until_steps_cmplt")),
                DataField::new(2, Value::U32(first_child_index as u32)),
                DataField::new(4, Value::U32(iterations)),
                DataField::new(18, Value::U8(if skip_last_rest_step { 1 } else { 0 })),
            ],
        },
    });
    messages.push(data_msg);

    Ok(())
}

// Helper function to count steps for the workout message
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
                messages += 1 + child_msgs; // +1 for the repeat message itself
            }
        }
    }

    (flattened, messages)
}
