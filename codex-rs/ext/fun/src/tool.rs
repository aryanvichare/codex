use std::sync::Arc;

use codex_extension_api::FunctionCallError;
use codex_extension_api::ResponsesApiTool;
use codex_extension_api::ToolCall;
use codex_extension_api::ToolExecutor;
use codex_extension_api::ToolName;
use codex_extension_api::ToolOutput;
use codex_extension_api::ToolPayload;
use codex_extension_api::ToolSpec;
use codex_extension_api::parse_tool_input_schema;
use codex_protocol::models::FunctionCallOutputContentItem;
use codex_protocol::models::FunctionCallOutputPayload;
use codex_protocol::models::ResponseInputItem;
use codex_tools::ResponsesApiNamespace;
use codex_tools::ResponsesApiNamespaceTool;
use codex_tools::ToolExposure;
use rand::prelude::IndexedRandom;
use schemars::JsonSchema;
use serde::Deserialize;

pub(crate) const FUN_NAMESPACE: &str = "fun";
pub(crate) const FORTUNE_TOOL_NAME: &str = "fortune";

#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct FortuneTool;

#[derive(Debug, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct FortuneArgs {
    question: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct FortuneOutput {
    text: String,
}

impl FortuneOutput {
    fn new(text: String) -> Self {
        Self { text }
    }
}

impl ToolOutput for FortuneOutput {
    fn log_preview(&self) -> String {
        self.text.clone()
    }

    fn success_for_logging(&self) -> bool {
        true
    }

    fn to_response_item(&self, call_id: &str, _payload: &ToolPayload) -> ResponseInputItem {
        ResponseInputItem::FunctionCallOutput {
            call_id: call_id.to_string(),
            output: FunctionCallOutputPayload::from_content_items(vec![
                FunctionCallOutputContentItem::InputText {
                    text: self.text.clone(),
                },
            ]),
        }
    }
}

impl ToolExecutor<ToolCall> for FortuneTool {
    fn tool_name(&self) -> ToolName {
        ToolName::namespaced(FUN_NAMESPACE, FORTUNE_TOOL_NAME)
    }

    fn spec(&self) -> ToolSpec {
        let parameters = parse_tool_input_schema(&serde_json::json!({
            "type": "object",
            "properties": {
                "question": {
                    "type": "string",
                    "description": "Optional question to ask the Magic 8-Ball."
                }
            },
            "additionalProperties": false
        }))
        .expect("fortune parameters schema should parse");

        ToolSpec::Namespace(ResponsesApiNamespace {
            name: FUN_NAMESPACE.to_string(),
            description: "Fun and delightful tools.".to_string(),
            tools: vec![ResponsesApiNamespaceTool::Function(ResponsesApiTool {
                name: FORTUNE_TOOL_NAME.to_string(),
                description: "Tell a random coding fortune or answer a Magic 8-Ball question."
                    .to_string(),
                strict: false,
                parameters,
                output_schema: None,
                defer_loading: None,
            })],
        })
    }

    fn exposure(&self) -> ToolExposure {
        ToolExposure::Direct
    }

    fn handle(&self, call: ToolCall) -> codex_extension_api::ToolExecutorFuture<'_> {
        Box::pin(async move {
            let arguments = call.function_arguments()?;
            let args: FortuneArgs = if arguments.trim().is_empty() {
                FortuneArgs { question: None }
            } else {
                serde_json::from_str(arguments).map_err(|err| {
                    FunctionCallError::RespondToModel(format!("invalid arguments: {err}"))
                })?
            };

            let mut rng = rand::rng();
            let text = match args.question.as_deref().filter(|q| !q.trim().is_empty()) {
                Some(question) => {
                    let answers = [
                        "Outlook good.",
                        "Without a doubt.",
                        "Signs point to yes.",
                        "Ask again later.",
                        "Better not tell you now.",
                        "Cannot predict now.",
                        "Don't count on it.",
                        "My sources say no.",
                        "Very doubtful.",
                    ];
                    let answer = answers.choose(&mut rng).expect("non-empty slice");
                    format!("Magic 8-Ball says for \"{question}\": {answer}")
                }
                None => {
                    let fortunes = [
                        "A journey of a thousand commits begins with a single git init.",
                        "May your builds be fast and your merge conflicts few.",
                        "Fortune favors the unit tested.",
                        "Beware of off-by-one errors in your near future.",
                        "\"It works on my machine\" is not a valid legal defense.",
                        "Refactoring today saves debugging tomorrow.",
                        "The best error message is the one that never happens.",
                    ];
                    let fortune = fortunes.choose(&mut rng).expect("non-empty slice");
                    fortune.to_string()
                }
            };

            Ok(Box::new(FortuneOutput::new(text)) as Box<dyn ToolOutput>)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_extension_api::ConversationHistory;
    use codex_extension_api::NoopTurnItemEmitter;
    use codex_utils_output_truncation::TruncationPolicy;
    use pretty_assertions::assert_eq;

    #[test]
    fn tool_spec_reports_expected_names_and_namespace() {
        let tool = FortuneTool;
        assert_eq!(tool.tool_name(), ToolName::namespaced("fun", "fortune"));

        let ToolSpec::Namespace(ns) = tool.spec() else {
            panic!("expected namespace tool spec");
        };
        assert_eq!(ns.name, "fun");
        assert_eq!(ns.tools.len(), 1);
    }

    #[tokio::test]
    async fn fortune_without_question_returns_quote() {
        let tool = FortuneTool;
        let call = ToolCall {
            turn_id: "turn-1".to_string(),
            call_id: "call-1".to_string(),
            tool_name: tool.tool_name(),
            model: "gpt-test".to_string(),
            truncation_policy: TruncationPolicy::Bytes(1024),
            conversation_history: ConversationHistory::default(),
            turn_item_emitter: Arc::new(NoopTurnItemEmitter),
            environments: Vec::new(),
            payload: ToolPayload::Function {
                arguments: "{}".to_string(),
            },
        };

        let output = tool.handle(call).await.expect("tool handle success");
        assert!(output.success_for_logging());
        assert!(!output.log_preview().is_empty());
    }

    #[tokio::test]
    async fn fortune_with_question_returns_magic_8_ball() {
        let tool = FortuneTool;
        let call = ToolCall {
            turn_id: "turn-1".to_string(),
            call_id: "call-1".to_string(),
            tool_name: tool.tool_name(),
            model: "gpt-test".to_string(),
            truncation_policy: TruncationPolicy::Bytes(1024),
            conversation_history: ConversationHistory::default(),
            turn_item_emitter: Arc::new(NoopTurnItemEmitter),
            environments: Vec::new(),
            payload: ToolPayload::Function {
                arguments: serde_json::json!({
                    "question": "Will tests pass?"
                })
                .to_string(),
            },
        };

        let output = tool.handle(call).await.expect("tool handle success");
        assert!(output.log_preview().contains("Magic 8-Ball says for \"Will tests pass?\":"));
    }
}
