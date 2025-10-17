# gcjson-to-fit

Convert Garmin Connect workout JSON files to FIT (Flexible and Interoperable
Data Transfer) format.

## What is FIT?

FIT is a binary file format developed by Garmin for storing fitness and health
data. It's designed to be compact, efficient, and extensible. FIT files are used
by most Garmin devices to store workouts, activities, courses, and settings.

### Key FIT Concepts

- **Messages**: FIT files contain sequences of messages (FileId, Workout,
  WorkoutStep, etc.)
- **Definition Messages**: Describe the structure of subsequent data messages
- **Data Messages**: Contain the actual field values
- **Field Numbers**: Each field in a message type has a unique number (e.g.,
  field 254 is always message_index)
- **Base Types**: Define the data type of each field (0=enum, 2=uint8, 4=uint16,
  6=uint32, 7=string, etc.)
- **Scale/Offset**: Many fields use scale/offset to efficiently store floating
  point values as integers

### External Documentation

- [**Official FIT SDK**](https://developer.garmin.com/fit/overview/)
  - Download includes `Profile.xlsx` with complete field definitions
  - Contains protocol documentation and examples
- [**FIT File Types**](https://developer.garmin.com/fit/file-types/)
- [**fit-rust Library**](https://github.com/bombsimon/fit-rust)
  - Rust library for reading/writing FIT files
  - Used by this project for FIT generation

## How This Project Works

### Architecture

This project consists of three main components:

1. **JSON Parsing**: Parses Garmin Connect workout JSON files
   into Rust structs
2. **FIT Generation**: Converts workout structs into FIT messages
3. **CLI**: Command-line interface for conversion, comparing and dumping

### Conversion Process

1. **Parse JSON**: Read Garmin Connect JSON and deserialize into `Workout` struct
   - Handles nested repeat groups
   - Preserves all step properties and metadata
   - Extracts 30+ fields from each workout step

2. **Generate FIT Messages**:
   - **FileId Message**: Identifies this as a workout file
   - **FileCreator Message**: Software version information
   - **Workout Message**: Overall workout metadata (name, sport, step count)
   - **WorkoutStep Messages**: Individual steps and repeat groups

3. **Write Binary**: Serialize messages to FIT binary format using fit-rust library

### Message Structure

Each FIT message requires:

1. **Definition Message**: Declares field structure

   ```rust
   FieldDefinition::new(field_num, size, endian, base_type)
   ```

2. **Data Message**: Contains actual values

   ```rust
   DataField::new(field_num, value)
   ```

### WorkoutStep Field Reference

Common field numbers used in WorkoutStep messages:

| Field | Type   | Description                                                                                    |
| ----- | ------ | ---------------------------------------------------------------------------------------------- |
| 254   | U16    | message_index - Sequential step number                                                         |
| 0     | String | wkt_step_name - Step name (optional)                                                           |
| 1     | Enum   | duration_type - How long the step lasts (time, distance, reps, open, repeat_until_steps_cmplt) |
| 2     | U32    | duration_value - Duration in milliseconds, centimeters, or iteration count                     |
| 3     | Enum   | target_type - What to target (open, heart_rate, speed, power, cadence)                         |
| 4     | U32    | target_value - Target range encoded as (high << 16) \| low                                     |
| 7     | Enum   | intensity - Step intensity (warmup, active, recovery, rest, cooldown)                          |
| 12    | U16    | weight - Weight for strength exercises                                                         |
| 13    | Enum   | weight_display_unit - Unit for weight (kilogram, pound)                                        |
| 18    | U8     | **skip_last_rest_step** - Skip last recovery in repeat (0=no, 1=yes)                           |
| 19    | Enum   | secondary_target_type - Secondary target (optional)                                            |
| 20    | U32    | secondary_target_value - Secondary target range                                                |

### Definition Message Optimization

To minimize file size, we track the last definition type emitted and only write
a new definition when the field structure changes. This is handled via the
`StepDefType` enum:

```rust
enum StepDefType {
    WithDuration,    // Steps with duration_value field
    WithoutDuration, // Steps without duration_value (e.g., open duration)
    Repeat,          // Repeat group steps
}
```

## Usage

### Converting a Workout

```bash
cargo run -- input.json output.fit
```

### Dumping a FIT File

To examine the contents of a FIT file:

```bash
cargo run --bin dump_fit workout.fit
```

This shows all WorkoutStep messages with their field numbers and values.

## Known Limitations

1. **Speed Target Encoding**: Target type "speed" is recognized but not fully
   encoded (field 4 writes 0)
2. **Incomplete Field Support**: While we parse 30+ fields from JSON, only
   critical fields are written to FIT
3. **SubSport Hardcoded**: Always writes "generic" for sub_sport field
4. **No Validation**: Doesn't validate logical constraints (e.g., duration
   values must be > 0)

## Development Notes

### Adding New Fields

1. Check `Profile.xlsx` from FIT SDK for field number and type
2. Add to `FieldDefinition` in the appropriate definition message
3. Add corresponding `DataField` in data message
4. If fit-rust doesn't recognize it, add to `get_field_type.rs` in fit-rust
5. Test with `dump_fit` to verify encoding

### Endianness Note

The `endian` parameter in `FieldDefinition::new()` is inverted:

- `true` in definition = write as little endian
- `false` in definition = write as big endian

This is a quirk of the fit-rust API.
