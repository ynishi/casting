/// API specification fetching and formatting

/// Fetch and parse OpenAPI spec from URL
pub fn fetch_api_spec(spec_url: &str) -> anyhow::Result<openapiv3::OpenAPI> {
    println!("🌐 Fetching API spec from: {}", spec_url);

    let response = reqwest::blocking::get(spec_url)?;
    if !response.status().is_success() {
        anyhow::bail!("Failed to fetch spec: HTTP {}", response.status());
    }

    let spec_text = response.text()?;
    let spec: openapiv3::OpenAPI = serde_json::from_str(&spec_text).or_else(|e1| {
        serde_yaml::from_str(&spec_text).map_err(|e2| {
            anyhow::anyhow!(
                "Failed to parse API spec. This tool supports OpenAPI v3 only.\n\
                     JSON parse error: {}\n\
                     YAML parse error: {}\n\
                     Note: Swagger v2 is not supported. Please use OpenAPI v3 spec.",
                e1,
                e2
            )
        })
    })?;

    println!("✅ Successfully parsed OpenAPI v{} spec", spec.openapi);
    Ok(spec)
}

/// Convert OpenAPI spec to help text format
pub fn format_api_spec_as_help(spec: &openapiv3::OpenAPI) -> String {
    let mut help = String::new();

    // API Info
    help.push_str(&format!("API: {}\n", spec.info.title));
    if let Some(desc) = &spec.info.description {
        help.push_str(&format!("Description: {}\n", desc));
    }
    help.push_str(&format!("Version: {}\n\n", spec.info.version));

    // Endpoints
    help.push_str("Available Endpoints:\n\n");

    for (path, path_item) in &spec.paths.paths {
        if let openapiv3::ReferenceOr::Item(item) = path_item {
            for (method, operation) in [
                ("GET", &item.get),
                ("POST", &item.post),
                ("PUT", &item.put),
                ("DELETE", &item.delete),
                ("PATCH", &item.patch),
            ] {
                if let Some(op) = operation {
                    help.push_str(&format!("{} {}\n", method, path));
                    if let Some(summary) = &op.summary {
                        help.push_str(&format!("  Summary: {}\n", summary));
                    }
                    if let Some(desc) = &op.description {
                        help.push_str(&format!("  Description: {}\n", desc));
                    }

                    // Parameters
                    if !op.parameters.is_empty() {
                        help.push_str("  Parameters:\n");
                        for param_ref in &op.parameters {
                            if let openapiv3::ReferenceOr::Item(param) = param_ref {
                                match param {
                                    openapiv3::Parameter::Query { parameter_data, .. }
                                    | openapiv3::Parameter::Path { parameter_data, .. }
                                    | openapiv3::Parameter::Header { parameter_data, .. } => {
                                        let required = if parameter_data.required {
                                            " (required)"
                                        } else {
                                            ""
                                        };
                                        help.push_str(&format!(
                                            "    - {}{}\n",
                                            parameter_data.name, required
                                        ));
                                        if let Some(desc) = &parameter_data.description {
                                            help.push_str(&format!("      {}\n", desc));
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }

                    help.push('\n');
                }
            }
        }
    }

    help
}
