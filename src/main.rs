use anyhow::{Context, Result, anyhow};
use geno::{ast, case};
use std::{
    collections::HashMap,
    fmt::Write as _,
    io::{self, Read},
};

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }

    std::process::exit(0);
}

fn run() -> anyhow::Result<()> {
    let stdin = io::stdin();
    let mut handle = stdin.lock();
    let mut buffer = Vec::new();

    // Read all bytes from stdin into the buffer
    handle
        .read_to_end(&mut buffer)
        .context("Unable to read AST from stdin")?;

    let schema: ast::Schema =
        rmp_serde::from_slice(&buffer).context("Unable to deserialize AST from stdin")?;

    let output = generate(&schema)?;

    print!("{}", output);

    Ok(())
}

fn generate(schema: &ast::Schema) -> Result<String> {
    let mut out = String::new();

    let elements = schema.flatten_elements();
    let states: Vec<(String, &Vec<_>)> = elements
        .iter()
        .filter_map(|e| {
            if let ast::Element::Struct { ident, fields, .. } = e
                && ident.as_str().ends_with("State")
            {
                Some((ident.name.to_owned(), fields))
            } else {
                None
            }
        })
        .collect();
    let cmds: HashMap<String, &Vec<_>> = elements
        .iter()
        .filter_map(|e| {
            if let ast::Element::Struct { ident, fields, .. } = e
                && ident.as_str().ends_with("Cmd")
            {
                Some((ident.name.to_owned(), fields))
            } else {
                None
            }
        })
        .collect();

    for state in states.iter() {
        let state_struct_name = &state.0;
        let cmd_struct_name: String =
            state_struct_name.strip_suffix("State").unwrap().to_owned() + "Cmd";
        let cmd_fields = cmds
            .get(&cmd_struct_name)
            .ok_or_else(|| anyhow!("No struct `{}` found for `{}`", cmd_struct_name, state.0))?;

        writeln!(out).unwrap();
        writeln!(out, "impl {} {{", state.0).unwrap();

        // Write the method body first
        let mut body = String::new();
        let mut no_fields_to_copy = true;

        writeln!(body, "        false").unwrap();

        for field in state.1.iter() {
            let field_name = field.1.name.as_str();

            if field.0.iter().find(|f| f.0.name == "readOnly").is_some() {
                continue;
            }

            cmd_fields
                .iter()
                .find(|f| f.1.name.as_str() == field_name)
                .ok_or_else(|| {
                    anyhow!(
                        "No field named '{}' found in command structure '{}'; check struct '{}'",
                        field_name,
                        cmd_struct_name,
                        state_struct_name
                    )
                })?;

            no_fields_to_copy = false;

            let rust_field_name = case::to_snake(field_name);

            match field.2.field_type {
                ast::FieldType::Array(_, _) => {
                    writeln!(
                        body,
                        "            | update_slice_if_some(&mut self.{}, &cmd.{})",
                        rust_field_name, rust_field_name
                    )
                    .unwrap();
                }
                _ => {
                    writeln!(
                        body,
                        "            | update_if_some(&mut self.{}, &cmd.{})",
                        rust_field_name, rust_field_name
                    )
                    .unwrap();
                }
            }
        }

        // Now write the method definition adjust for no fields
        writeln!(
            out,
            "    pub fn update_from_cmd(&mut self, {}cmd: &{}) -> bool {{",
            if no_fields_to_copy { "_" } else { "" },
            cmd_struct_name
        )
        .unwrap();

        write!(out, "{}", body).unwrap();
        writeln!(out, "    }}").unwrap();
        writeln!(out, "}}").unwrap();
    }

    Ok(out)
}
