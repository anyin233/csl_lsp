#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionCategory {
    Keyword,
    Type,
    Builtin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionSpec {
    pub label: String,
    pub category: CompletionCategory,
}

const KEYWORDS: &[&str] = &[
    "asm", "break", "comptime", "const", "continue", "else", "enum", "export", "extern", "false",
    "fn", "for", "if", "inline", "linkname", "param", "return", "struct", "switch", "task", "true",
    "union", "var", "volatile", "while",
];

const TYPES: &[&str] = &[
    "bf16",
    "bool",
    "cb16",
    "color",
    "comptime_enum",
    "comptime_float",
    "comptime_int",
    "comptime_string",
    "comptime_struct",
    "comptime_union",
    "control_task_id",
    "data_task_id",
    "f16",
    "f32",
    "i8",
    "i16",
    "i32",
    "i64",
    "local_task_id",
    "type",
    "u8",
    "u16",
    "u32",
    "u64",
    "void",
];

const BUILTINS: &[&str] = &[
    "@activate",
    "@add16",
    "@addc16",
    "@allocate_fifo",
    "@and16",
    "@as",
    "@assert",
    "@bind_control_task",
    "@bind_data_task",
    "@bind_local_task",
    "@bitcast",
    "@block",
    "@clz",
    "@comptime_assert",
    "@comptime_print",
    "@concat_structs",
    "@constants",
    "@ctz",
    "@dfilt",
    "@dimensions",
    "@element_count",
    "@element_type",
    "@export_name",
    "@export_symbol",
    "@fabsh",
    "@fabss",
    "@faddh",
    "@faddhs",
    "@fadds",
    "@fh2s",
    "@fh2xp16",
    "@field",
    "@fmach",
    "@fmachs",
    "@fmacs",
    "@fmaxh",
    "@fmaxs",
    "@fmovh",
    "@fmovs",
    "@fmulh",
    "@fmuls",
    "@fnegh",
    "@fnegs",
    "@fnormh",
    "@fnorms",
    "@fp16",
    "@fs2h",
    "@fs2xp16",
    "@fscaleh",
    "@fscales",
    "@fsubh",
    "@fsubs",
    "@get_array",
    "@get_color",
    "@get_config",
    "@get_config_unchecked",
    "@get_control_task_id",
    "@get_data_task_id",
    "@get_dsd",
    "@get_dsr",
    "@get_filter_id",
    "@get_input_queue",
    "@get_int",
    "@get_local_task_id",
    "@get_output_queue",
    "@get_rectangle",
    "@get_string_from_byte",
    "@get_symbol_id",
    "@get_symbol_value",
    "@get_tensor_ptr",
    "@get_ut_id",
    "@get_xdsr",
    "@has_exported_tensors",
    "@has_field",
    "@import_comptime_value",
    "@import_module",
    "@increment_dsd_offset",
    "@initialize_queue",
    "@is_arch",
    "@is_comptime",
    "@is_same_type",
    "@load_to_dsr",
    "@map",
    "@mov16",
    "@mov32",
    "@or16",
    "@popcnt",
    "@ptrcast",
    "@queue_flush",
    "@random16",
    "@range",
    "@range_start",
    "@rank",
    "@rpc",
    "@sar16",
    "@set_active_prng",
    "@set_color_config",
    "@set_config",
    "@set_config_unchecked",
    "@set_control_task_table",
    "@set_dsd_base_addr",
    "@set_dsd_length",
    "@set_dsd_stride",
    "@set_empty_queue_handler",
    "@set_fifo_read_length",
    "@set_fifo_write_length",
    "@set_rectangle",
    "@set_teardown_handler",
    "@set_tile_code",
    "@sll16",
    "@slr16",
    "@strcat",
    "@strlen",
    "@sub16",
    "@type_of",
    "@unblock",
    "@xor16",
    "@xp162fh",
    "@xp162fs",
    "@zeros",
];

pub fn catalog() -> Vec<CompletionSpec> {
    let keyword_items = KEYWORDS.iter().map(|label| CompletionSpec {
        label: (*label).to_owned(),
        category: CompletionCategory::Keyword,
    });

    let type_items = TYPES.iter().map(|label| CompletionSpec {
        label: (*label).to_owned(),
        category: CompletionCategory::Type,
    });

    let builtin_items = BUILTINS.iter().map(|label| CompletionSpec {
        label: (*label).to_owned(),
        category: CompletionCategory::Builtin,
    });

    keyword_items
        .chain(type_items)
        .chain(builtin_items)
        .collect()
}

pub fn specs_for_prefix(prefix: &str) -> Vec<CompletionSpec> {
    catalog()
        .into_iter()
        .filter(|spec| spec.label.starts_with(prefix))
        .collect()
}

pub fn labels_for_prefix(prefix: &str) -> Vec<String> {
    specs_for_prefix(prefix)
        .into_iter()
        .map(|spec| spec.label)
        .collect()
}

pub fn is_keyword(candidate: &str) -> bool {
    KEYWORDS.iter().any(|token| token == &candidate)
}

pub fn is_type(candidate: &str) -> bool {
    TYPES.iter().any(|token| token == &candidate)
}

pub fn is_builtin(candidate: &str) -> bool {
    BUILTINS.iter().any(|token| token == &candidate)
}
