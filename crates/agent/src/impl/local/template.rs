use super::model::Request;
use crate::spec::PromptRenderAlg;

#[derive(Debug, Default, Clone, Copy)]
pub struct PromptRenderer;

impl PromptRenderAlg for PromptRenderer {
    type Request = Request;

    fn render_prompt(&self, template: Option<&str>, request: &Self::Request) -> String {
        match template {
            Some(template) if template.contains("{{prompt}}") => {
                template.replace("{{prompt}}", &request.prompt)
            }
            Some(template) if !template.trim().is_empty() => {
                format!("{template}\n\n{}", request.prompt)
            }
            _ => request.prompt.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_prompt_placeholder() {
        let renderer = PromptRenderer;
        let request = Request {
            prompt: "hello".to_owned(),
        };
        assert_eq!(
            renderer.render_prompt(Some("system:\n{{prompt}}"), &request),
            "system:\nhello"
        );
    }

    #[test]
    fn prefixes_when_no_placeholder_is_present() {
        let renderer = PromptRenderer;
        let request = Request {
            prompt: "hello".to_owned(),
        };
        assert_eq!(
            renderer.render_prompt(Some("system"), &request),
            "system\n\nhello"
        );
    }
}
