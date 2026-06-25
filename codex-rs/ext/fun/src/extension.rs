use std::sync::Arc;

use codex_core::config::Config;
use codex_extension_api::ExtensionData;
use codex_extension_api::ExtensionRegistryBuilder;
use codex_extension_api::ToolContributor;

use crate::tool::FortuneTool;

#[derive(Clone, Default)]
struct FunExtension;

impl ToolContributor for FunExtension {
    fn tools(
        &self,
        _session_store: &ExtensionData,
        _thread_store: &ExtensionData,
    ) -> Vec<Arc<dyn codex_extension_api::ToolExecutor<codex_extension_api::ToolCall>>> {
        vec![Arc::new(FortuneTool)]
    }
}

/// Registers the fun extension contributors into the extension registry.
pub fn install(registry: &mut ExtensionRegistryBuilder<Config>) {
    registry.tool_contributor(Arc::new(FunExtension));
}
