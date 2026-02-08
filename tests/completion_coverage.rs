fn labels() -> std::collections::HashSet<String> {
    csl_lsp::completion::catalog()
        .into_iter()
        .map(|spec| spec.label)
        .collect()
}

#[test]
fn completion_catalog_includes_all_documented_csl_builtins() {
    let labels = labels();
    let documented_builtins = [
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
        "@range_step",
        "@range_stop",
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
        "@set_local_color_config",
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

    let missing: Vec<&str> = documented_builtins
        .iter()
        .copied()
        .filter(|symbol| !labels.contains(*symbol))
        .collect();

    assert!(
        missing.is_empty(),
        "missing documented builtins: {:?}",
        missing
    );
}

#[test]
fn completion_catalog_includes_extended_documented_keywords_and_types() {
    let labels = labels();

    let documented_keywords = ["align", "and", "anytype", "linksection", "or"];
    let documented_types = [
        "direction",
        "dsr_dest",
        "dsr_fifo_dest",
        "dsr_fifo_src1",
        "dsr_src0",
        "dsr_src1",
        "fabin_dsd",
        "fabout_dsd",
        "imported_module",
        "input_queue",
        "mem1d_dsd",
        "mem4d_dsd",
        "output_queue",
        "range",
        "ut_id",
        "xdsr",
    ];

    let missing_keywords: Vec<&str> = documented_keywords
        .iter()
        .copied()
        .filter(|symbol| !labels.contains(*symbol))
        .collect();
    let missing_types: Vec<&str> = documented_types
        .iter()
        .copied()
        .filter(|symbol| !labels.contains(*symbol))
        .collect();

    assert!(
        missing_keywords.is_empty(),
        "missing documented keywords: {:?}",
        missing_keywords
    );
    assert!(
        missing_types.is_empty(),
        "missing documented types: {:?}",
        missing_types
    );
}

#[test]
fn completion_catalog_includes_tutorial_csl_symbols() {
    let labels = labels();
    let tutorial_symbols = ["layout", "RAMP", "NORTH", "SOUTH", "EAST", "WEST"];

    let missing: Vec<&str> = tutorial_symbols
        .iter()
        .copied()
        .filter(|symbol| !labels.contains(*symbol))
        .collect();

    assert!(
        missing.is_empty(),
        "missing tutorial symbols: {:?}",
        missing
    );
}
