use std::collections::HashMap;

use crate::{
    config::ConfigError,
    models::{
        config::toml_config_models::TomlTool,
        tools::{list_dir_tool::ListDirTool, read_file_tool::ReadFileTool, tool::HarnessTool},
    },
};

pub mod list_dir_tool;
pub mod read_file_tool;
pub mod tool;
pub mod write_file_tool;

/// Returns all tools boxed in a single array
pub fn get_all_tools(
    raw: &HashMap<String, TomlTool>,
) -> Result<HashMap<String, Box<dyn HarnessTool>>, ConfigError> {
    let mut res_map: HashMap<String, Box<dyn HarnessTool>> = HashMap::new();
    res_map.insert(
        ListDirTool::NAME.into(),
        Box::new(ListDirTool::from_entry(raw.get(ListDirTool::NAME))?),
    );
    res_map.insert(
        ReadFileTool::NAME.into(),
        Box::new(ReadFileTool::from_entry(raw.get(ReadFileTool::NAME))?),
    );
    Ok(res_map)
}
