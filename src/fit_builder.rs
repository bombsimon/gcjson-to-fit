use fit_profile_parser::profile::messages::FitFieldMetadata;

use fit_rust::protocol::{
    DataMessage, DefinitionMessage, FieldDefinition, FitDataMessage, FitDefinitionMessage,
    FitMessage, FitMessageHeader, data_field::DataField, message_type::MessageType, value::Value,
};

#[derive(Default)]
pub struct FitMessageBuilder {
    definitions: Vec<FieldDefinition>,
    values: Vec<DataField>,
}

impl FitMessageBuilder {
    pub fn new() -> Self {
        Self {
            definitions: Vec::new(),
            values: Vec::new(),
        }
    }

    pub fn field(mut self, field: &impl FitFieldMetadata, value: Value) -> Self {
        // For variable-length fields (like byte arrays), calculate size from value
        let size = match &value {
            Value::ArrU8(arr) => arr.len() as u8,
            Value::String(s) => s.len() as u8,
            _ => field.size(),
        };

        self.definitions.push(FieldDefinition::new(
            field.field_def_num(),
            size,
            true,
            field.base_type(),
        ));

        self.values
            .push(DataField::new(field.field_def_num(), value));

        self
    }

    pub fn build(self, msg_type: MessageType, local_num: u8) -> (FitMessage, FitMessage) {
        let def = FitMessage::Definition(FitDefinitionMessage {
            header: FitMessageHeader::new(true, local_num),
            data: DefinitionMessage::new(
                false,
                self.definitions.len() as u8,
                self.definitions,
                msg_type,
            ),
        });

        let data = FitMessage::Data(FitDataMessage {
            header: FitMessageHeader::new(false, local_num),
            data: DataMessage {
                message_type: msg_type,
                values: self.values,
            },
        });

        (def, data)
    }
}
