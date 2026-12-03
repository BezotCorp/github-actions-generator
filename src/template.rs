use std::{collections::BTreeMap, error::Error};

use include_dir::{Dir, include_dir};
use regex::Regex;

static TEMPLATES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/templates");

pub(crate) struct Template {
    content: &'static str,
}

impl Template {
    pub(crate) fn load(path: &str) -> Result<Self, Box<dyn Error>> {
        let file = TEMPLATES
            .get_file(path)
            .ok_or_else(|| format!("Template not found: {path}"))?;

        let content = file
            .contents_utf8()
            .ok_or_else(|| format!("Invalid UTF-8 template: {path}"))?;

        Ok(Self { content })
    }

    pub(crate) fn render(
        &self,
        variables: &BTreeMap<&str, String>,
    ) -> Result<String, Box<dyn Error>> {
        let pattern = Regex::new(r"<<@\s*([a-zA-Z_][a-zA-Z0-9_]*)\s*@>>")?;

        let mut output = String::new();
        let mut position = 0;

        for captures in pattern.captures_iter(self.content) {
            let placeholder = captures
                .get(0)
                .ok_or("Invalid placeholder")?;

            let name = captures
                .get(1)
                .ok_or("Missing variable name")?
                .as_str();

            let value = variables
                .get(name)
                .ok_or_else(|| format!("Missing template variable: {name}"))?;

            output.push_str(&self.content[position..placeholder.start()]);
            output.push_str(value);

            position = placeholder.end();
        }

        output.push_str(&self.content[position..]);

        if output.contains("<<@") {
            return Err("Unresolved template placeholder".into());
        }

        Ok(output)
    }
}
