//! Probe port validation template

use crate::check::{CheckFn, ParamType, ParameterDesc, Template};
use crate::diagnostic::Diagnostic;
use crate::extract;
use serde::Deserialize;
use std::any::Any;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProbePortParams {
    probe_type: String,
}

fn parse_params(params: serde_json::Value) -> anyhow::Result<Box<dyn Any>> {
    let params: ProbePortParams = serde_json::from_value(params)?;
    Ok(Box::new(params))
}

fn instantiate(params: Box<dyn Any>) -> anyhow::Result<CheckFn> {
    let params = params.downcast::<ProbePortParams>()
        .map_err(|_| anyhow::anyhow!("Failed to downcast params"))?;
    
    let probe_type = params.probe_type.clone();
    
    Ok(Box::new(move |_ctx, object| {
        let mut diagnostics = Vec::new();

        for container in extract::containers(object) {
            let probe = match probe_type.as_str() {
                "liveness" => &container.liveness_probe,
                "readiness" => &container.readiness_probe,
                "startup" => &container.startup_probe,
                _ => continue,
            };

            if let Some(p) = probe {
                // Check if probe uses HTTP GET with a port
                if let Some(http_get) = &p.http_get {
                    // Port should be explicitly specified (not null)
                    if http_get.port.is_null() {
                        diagnostics.push(Diagnostic::new(format!(
                            "Container '{}' {} probe does not specify a port",
                            container.name, probe_type
                        )));
                    }
                }

                // Check if probe uses TCP socket with a port
                if let Some(tcp_socket) = &p.tcp_socket {
                    if tcp_socket.port.is_null() {
                        diagnostics.push(Diagnostic::new(format!(
                            "Container '{}' {} probe does not specify a port",
                            container.name, probe_type
                        )));
                    }
                }
            }
        }

        diagnostics
    }))
}

pub fn liveness_port_template() -> Template {
    Template::new(
        "liveness-port",
        "Liveness Probe Port",
        "Checks that liveness probes specify explicit ports",
    )
    .supports("DeploymentLike")
    .parameter(ParameterDesc::optional(
        "probeType",
        ParamType::String,
        "Type of probe to check",
        serde_json::json!("liveness"),
    ))
    .build(parse_params, instantiate)
}

pub fn readiness_port_template() -> Template {
    Template::new(
        "readiness-port",
        "Readiness Probe Port",
        "Checks that readiness probes specify explicit ports",
    )
    .supports("DeploymentLike")
    .parameter(ParameterDesc::optional(
        "probeType",
        ParamType::String,
        "Type of probe to check",
        serde_json::json!("readiness"),
    ))
    .build(parse_params, instantiate)
}

pub fn startup_port_template() -> Template {
    Template::new(
        "startup-port",
        "Startup Probe Port",
        "Checks that startup probes specify explicit ports",
    )
    .supports("DeploymentLike")
    .parameter(ParameterDesc::optional(
        "probeType",
        ParamType::String,
        "Type of probe to check",
        serde_json::json!("startup"),
    ))
    .build(parse_params, instantiate)
}

crate::register_template!(liveness_port_template);
crate::register_template!(readiness_port_template);
crate::register_template!(startup_port_template);
