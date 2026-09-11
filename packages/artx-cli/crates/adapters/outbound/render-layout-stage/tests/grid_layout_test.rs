use artx_adapter_render_layout_stage::LayoutStageRenderer;
use artx_port_outbound::TokenRenderer;

#[test]
fn test_renderer_creation() {
    let renderer = LayoutStageRenderer::new("css");
    assert_eq!(renderer.extension(), "css");
}
