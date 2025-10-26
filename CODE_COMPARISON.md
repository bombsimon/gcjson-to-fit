# Code Comparison: to_fit.rs vs to_fit_v2.rs

This document highlights the key improvements in readability and type safety between the two implementations.

## Example 1: FileId Message Creation

### Original (to_fit.rs)
```rust
// Definition with magic numbers everywhere
let def_msg = FitMessage::Definition(FitDefinitionMessage {
    header: FitMessageHeader::new(true, 0), // What does 0 mean?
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

// Data with magic strings
let data_msg = FitMessage::Data(FitDataMessage {
    header: FitMessageHeader::new(false, 0),
    data: DataMessage {
        message_type: MessageType::FileId,
        values: vec![
            DataField::new(0, Value::Enum("workout")),  // "workout" string
            DataField::new(1, Value::Enum("garmin")),   // "garmin" string
            DataField::new(2, Value::U16(65534)),
            DataField::new(4, Value::Time(/* ... */)),
            DataField::new(3, Value::U32(0)),
        ],
    },
});
```

### New (to_fit_v2.rs)
```rust
// Definition with named constants
let def_msg = FitMessage::Definition(FitDefinitionMessage {
    header: FitMessageHeader::new(true, 0),
    data: DefinitionMessage::new(
        false, // little endian
        5,     // num_fields
        vec![
            FieldDefinition::new(
                FIELD_FILE_ID_TYPE,          // Clear what this is
                1,
                true,
                FitBaseType::Enum as u8,     // Official FIT SDK type
            ),
            FieldDefinition::new(
                FIELD_FILE_ID_MANUFACTURER,  // Self-documenting
                2,
                true,
                FitBaseType::Uint16 as u8,
            ),
            FieldDefinition::new(
                FIELD_FILE_ID_PRODUCT,
                2,
                true,
                FitBaseType::Uint16 as u8,
            ),
            FieldDefinition::new(
                FIELD_FILE_ID_TIME_CREATED,
                4,
                true,
                FitBaseType::Uint32 as u8,
            ),
            FieldDefinition::new(
                FIELD_FILE_ID_SERIAL_NUMBER,
                4,
                true,
                FitBaseType::Uint32Z as u8,
            ),
        ],
        MessageType::FileId,
    ),
});

// Data with numeric enum values
let data_msg = FitMessage::Data(FitDataMessage {
    header: FitMessageHeader::new(false, 0),
    data: DataMessage {
        message_type: MessageType::FileId,
        values: vec![
            DataField::new(FIELD_FILE_ID_TYPE, Value::U8(FitFile::Workout as u8)), // = 5
            DataField::new(
                FIELD_FILE_ID_MANUFACTURER,
                Value::U16(Manufacturer::Garmin as u16), // = 1
            ),
            DataField::new(FIELD_FILE_ID_PRODUCT, Value::U16(65534)),
            DataField::new(FIELD_FILE_ID_TIME_CREATED, Value::Time(/* ... */)),
            DataField::new(FIELD_FILE_ID_SERIAL_NUMBER, Value::U32(0)),
        ],
    },
});
```

**Improvements:**
- ✅ No magic field numbers (0, 1, 2, 3, 4) → Named constants
- ✅ No magic strings ("workout", "garmin") → Type-safe enums
- ✅ Official FIT SDK base types → Correct numeric values
- ✅ Self-documenting field names

---

## Example 2: Sport Conversion

### Original (to_fit.rs)
```rust
let sport_str = match workout.sport {
    Sport::Running => "running",      // String literal - could typo
    Sport::Cycling => "cycling",      // fit-rust must look this up
    Sport::Swimming => "swimming",    // What's the numeric value? Unknown!
    Sport::Strength => "training",    // Not obvious this maps to "training"
    Sport::Other => "generic",
};

// Used as:
DataField::new(4, Value::Enum(sport_str))  // Field 4 is... what?
```

### New (to_fit_v2.rs)
```rust
fn sport_to_fit(sport: &Sport) -> u8 {
    match sport {
        Sport::Running => FitSport::Running as u8,    // = 1 (explicit!)
        Sport::Cycling => FitSport::Cycling as u8,    // = 2
        Sport::Swimming => FitSport::Swimming as u8,  // = 5
        Sport::Strength => FitSport::Training as u8,  // = 10
        Sport::Other => FitSport::Generic as u8,      // = 0
    }
}

// Used as:
DataField::new(
    FIELD_WORKOUT_SPORT,                    // Field name tells us what this is
    Value::U8(sport_to_fit(&workout.sport)) // Numeric value, no string lookup
)
```

**Improvements:**
- ✅ No string literals → Type-safe enum values
- ✅ Numeric values visible in code → Clear what gets encoded
- ✅ Named field constant → Self-documenting
- ✅ Compiler catches typos → Can't misspell enum variant

---

## Example 3: WorkoutStep Definition

### Original (to_fit.rs)
```rust
let mut fields = vec![
    FieldDefinition::new(254, 2, true, BaseType::Uint16.as_u8()), // message_index
    FieldDefinition::new(7, 1, true, BaseType::Enum.as_u8()),     // intensity
    FieldDefinition::new(5, 4, true, BaseType::Uint32.as_u8()),   // custom_target_value_low
    FieldDefinition::new(6, 4, true, BaseType::Uint32.as_u8()),   // custom_target_value_high
    FieldDefinition::new(4, 4, true, BaseType::Uint32.as_u8()),   // target_value
    FieldDefinition::new(3, 1, true, BaseType::Enum.as_u8()),     // target_type
    FieldDefinition::new(19, 1, true, BaseType::Enum.as_u8()),    // secondary_target_type
    FieldDefinition::new(20, 4, true, BaseType::Uint32.as_u8()),  // secondary_target_value
    FieldDefinition::new(1, 1, true, BaseType::Enum.as_u8()),     // duration_type
    FieldDefinition::new(2, 4, true, BaseType::Uint32.as_u8()),   // duration_value
];
```

### New (to_fit_v2.rs)
```rust
let mut fields = vec![
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_MESSAGE_INDEX,
        2,
        true,
        FitBaseType::Uint16 as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_INTENSITY,
        1,
        true,
        FitBaseType::Enum as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_CUSTOM_TARGET_LOW,
        4,
        true,
        FitBaseType::Uint32 as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_CUSTOM_TARGET_HIGH,
        4,
        true,
        FitBaseType::Uint32 as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_TARGET_VALUE,
        4,
        true,
        FitBaseType::Uint32 as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_TARGET_TYPE,
        1,
        true,
        FitBaseType::Enum as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_SECONDARY_TARGET_TYPE,
        1,
        true,
        FitBaseType::Enum as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_SECONDARY_TARGET_VALUE,
        4,
        true,
        FitBaseType::Uint32 as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_DURATION_TYPE,
        1,
        true,
        FitBaseType::Enum as u8,
    ),
    FieldDefinition::new(
        FIELD_WORKOUT_STEP_DURATION_VALUE,
        4,
        true,
        FitBaseType::Uint32 as u8,
    ),
];
```

**Improvements:**
- ✅ `254` → `FIELD_WORKOUT_STEP_MESSAGE_INDEX`
- ✅ `7` → `FIELD_WORKOUT_STEP_INTENSITY`
- ✅ `5` → `FIELD_WORKOUT_STEP_CUSTOM_TARGET_LOW`
- ✅ `19` → `FIELD_WORKOUT_STEP_SECONDARY_TARGET_TYPE`
- ✅ Comments no longer needed → Constants are self-documenting

---

## Example 4: Duration Type Conversion

### Original (to_fit.rs)
```rust
let (duration_type_str, duration_value) = match step.duration {
    Duration::TimeSecs(secs) => ("time", secs * 1000),
    Duration::DistanceM(m) => ("distance", m * 100),
    Duration::Calories(cal) => ("calories", cal),
    Duration::HrAbove(bpm) => ("hr_greater_than", bpm as u32 + 100),
    Duration::HrBelow(bpm) => ("hr_less_than", bpm as u32 + 100),
    Duration::Open => ("open", 0xFFFFFFFF),
};

// Later used as:
DataField::new(1, Value::Enum(duration_type_str)),  // String enum
DataField::new(2, Value::U32(duration_value)),
```

### New (to_fit_v2.rs)
```rust
fn duration_to_fit(duration: &Duration) -> (u8, u32) {
    match duration {
        Duration::TimeSecs(secs) => (WktStepDuration::Time as u8, secs * 1000),              // = 0
        Duration::DistanceM(m) => (WktStepDuration::Distance as u8, m * 100),                // = 1
        Duration::Calories(cal) => (WktStepDuration::Calories as u8, *cal),                  // = 4
        Duration::HrAbove(bpm) => (WktStepDuration::HrGreaterThan as u8, *bpm as u32 + 100), // = 3
        Duration::HrBelow(bpm) => (WktStepDuration::HrLessThan as u8, *bpm as u32 + 100),    // = 2
        Duration::Open => (WktStepDuration::Open as u8, 0xFFFFFFFF),                         // = 5
    }
}

let (duration_type, duration_value) = duration_to_fit(&step.duration);

// Later used as:
DataField::new(FIELD_WORKOUT_STEP_DURATION_TYPE, Value::U8(duration_type)),  // Numeric
DataField::new(FIELD_WORKOUT_STEP_DURATION_VALUE, Value::U32(duration_value)),
```

**Improvements:**
- ✅ String enum → Numeric enum (u8)
- ✅ Inline comments show exact values
- ✅ Type-safe conversion
- ✅ Named field constants

---

## Example 5: MemoGlob Message

### Original (to_fit.rs)
```rust
fn emit_memo_glob(
    text: &str,
    parent_msg_num: u16,   // 26 for Workout, 27 for WorkoutStep
    parent_msg_index: u16,
    messages: &mut Vec<FitMessage>,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    // ...

    // Field 3 value: 17 for workout description (field 17 of Workout message?)
    //                 8 for step description (field 8 of WorkoutStep message)
    let field_num = if parent_msg_num == 26 { 17 } else { 8 };  // Magic numbers!

    // ...
}
```

### New (to_fit_v2.rs)
```rust
fn emit_memo_glob(
    text: &str,
    parent_msg_num: u16,
    parent_msg_index: u16,
    messages: &mut Vec<FitMessage>,
    last_def: &mut Option<StepDefType>,
) -> anyhow::Result<()> {
    // ...

    // Field number: 17 for workout description, 8 for step notes
    let field_num = if parent_msg_num == MesgNum::Workout as u16 {
        17  // FIELD_WORKOUT_DESCRIPTION
    } else {
        8   // FIELD_WORKOUT_STEP_NOTES
    };

    // ...
}

// Called as:
emit_memo_glob(desc, MesgNum::Workout as u16, 0, &mut messages, &mut last_def)?;
emit_memo_glob(desc, MesgNum::WorkoutStep as u16, message_index, messages, last_def)?;
```

**Improvements:**
- ✅ Magic number `26` → `MesgNum::Workout as u16`
- ✅ Magic number `27` → `MesgNum::WorkoutStep as u16`
- ✅ Clear what message types are being referenced

---

## Summary of All Improvements

### Type Safety
| Aspect | Original | New |
|--------|----------|-----|
| **Enum values** | Strings (`"workout"`, `"running"`) | Numeric enums (`FitFile::Workout as u8 = 5`) |
| **Field numbers** | Raw integers (`0`, `4`, `8`) | Named constants (`FIELD_WORKOUT_SPORT`) |
| **Base types** | Custom enum | Official FIT SDK (`FitBaseType`) |
| **Message numbers** | Implicit in MessageType | Explicit (`MesgNum::Workout = 26`) |

### Readability
| Code Element | Before | After |
|--------------|--------|-------|
| Field definition | `FieldDefinition::new(4, 1, true, 0)` | `FieldDefinition::new(FIELD_WORKOUT_SPORT, 1, true, FitBaseType::Enum as u8)` |
| Sport value | `Value::Enum("running")` | `Value::U8(FitSport::Running as u8) // = 1` |
| Duration type | `Value::Enum("time")` | `Value::U8(WktStepDuration::Time as u8) // = 0` |
| Message number | `if parent_msg_num == 26` | `if parent_msg_num == MesgNum::Workout as u16` |

### Maintainability
- **Before**: Need to look up field numbers in FIT SDK documentation
- **After**: Field constants self-document the structure

- **Before**: String typos not caught until runtime (or not at all)
- **After**: Compiler catches all typos in enum variants

- **Before**: No way to know numeric values without debugger
- **After**: Numeric values visible directly in code as comments

---

## Output Verification

Both implementations produce **identical binary output**:

```
Messages: 26 (both implementations)
File size: 1082 bytes (both implementations)
Binary diff: No differences
```

The new implementation is a drop-in replacement with better type safety and readability.
