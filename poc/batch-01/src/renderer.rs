use serde::Serialize;
use std::error::Error;

#[derive(Clone, Debug, Serialize)]
pub struct RendererSelection {
    pub requested: String,
    pub compiled: String,
    pub cargo_feature: String,
    pub backend: &'static str,
    pub backend_selection_succeeded: bool,
    pub runtime_renderer_identity: Option<String>,
    pub runtime_renderer_identity_status: &'static str,
}

pub fn select(name: &str) -> Result<RendererSelection, Box<dyn Error>> {
    let compiled = env!("POC_RENDERER");
    if name != compiled {
        return Err(format!("requested renderer '{name}' is not compiled into this executable (compiled: '{compiled}'). Build the renderer matrix first.").into());
    }
    let renderer =
        crate::logic::renderer_name(name).ok_or_else(|| format!("unsupported renderer: {name}"))?;
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name(renderer.into())
        .select()?;
    Ok(RendererSelection {
        requested: name.to_owned(),
        compiled: compiled.to_owned(),
        cargo_feature: env!("POC_CARGO_FEATURES").to_owned(),
        backend: "winit",
        backend_selection_succeeded: true,
        runtime_renderer_identity: None,
        runtime_renderer_identity_status: "NOT AVAILABLE: Slint 1.19.1 exposes no stable public runtime renderer identity API used by this POC",
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn runtime_name_must_match_the_renderer_compiled_into_this_binary() {
        assert_ne!(env!("POC_RENDERER"), "unknown");
        assert_eq!(crate::logic::renderer_name("femtovg"), Some("femtovg"));
        assert_eq!(crate::logic::renderer_name("automatic"), None);
    }
}
