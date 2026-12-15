use std::error::Error;

pub fn select(name: &str) -> Result<(), Box<dyn Error>> {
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
    Ok(())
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
