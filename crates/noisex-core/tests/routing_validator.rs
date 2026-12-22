use noisex_audio::{AudioBackend, AudioEndpointInfo, MockAudioBackend};
use noisex_core::{
    AppConfig, EndpointRef, PipelineEndpointConfig, PipelineMode, RoutingValidation,
    RoutingValidator,
};

fn ep(endpoints: &[AudioEndpointInfo], device_id: &str) -> EndpointRef {
    let info = endpoints
        .iter()
        .find(|e| e.device_id == device_id)
        .unwrap_or_else(|| panic!("endpoint {device_id} must exist in mock setup"));
    EndpointRef::from_info(info)
}

fn pair(
    endpoints: &[AudioEndpointInfo],
    input_id: &str,
    output_id: &str,
) -> PipelineEndpointConfig {
    PipelineEndpointConfig {
        input_device: Some(ep(endpoints, input_id)),
        output_device: Some(ep(endpoints, output_id)),
        preferred_buffer_frames: Some(192),
    }
}

fn cfg_with(
    mode: PipelineMode,
    outbound_tx: PipelineEndpointConfig,
    inbound_rx: PipelineEndpointConfig,
) -> AppConfig {
    AppConfig {
        pipeline_mode: mode,
        outbound_tx,
        inbound_rx,
        ..AppConfig::default()
    }
}

#[test]
fn test_dr001_blocks_single_cable_bidirectional() {
    let backend = MockAudioBackend::default_desktop_setup();
    let endpoints = backend.list_endpoints(None).expect("list");

    // TX output and RX input are paired sides of the SAME default VB-Cable.
    let cfg = cfg_with(
        PipelineMode::Bidirectional,
        pair(&endpoints, "wasapi-mic-default", "wasapi-cable-a-render"),
        pair(
            &endpoints,
            "wasapi-cable-a-capture",
            "wasapi-headphones-default",
        ),
    );

    let res = RoutingValidator::validate(&cfg, None, &endpoints);
    assert_eq!(
        res.expect_err("single-cable bidirectional must be rejected")
            .code
            .as_wire_str(),
        "ERR_SINGLE_CABLE_BIDIRECTIONAL"
    );
    assert_eq!(
        RoutingValidator::classify(&cfg, None, &endpoints),
        RoutingValidation::InvalidSingleCableBidirectional
    );
}

#[test]
fn test_dr002_blocks_self_and_monitor_loopback() {
    let backend = MockAudioBackend::dual_cable_setup();
    let endpoints = backend.list_endpoints(None).expect("list");

    // TX input and output resolve to the same virtual-cable pair (CABLE-A capture -> CABLE-A render).
    let cfg = cfg_with(
        PipelineMode::OutboundOnly,
        pair(
            &endpoints,
            "wasapi-cable-a-capture",
            "wasapi-cable-a-render",
        ),
        PipelineEndpointConfig::default(),
    );
    let res = RoutingValidator::validate(&cfg, None, &endpoints);
    assert_eq!(
        res.expect_err("self-loopback must be rejected")
            .code
            .as_wire_str(),
        "ERR_FEEDBACK_LOOP"
    );

    // Mic Monitor render into the TX output cable (captured by the call app) must be blocked.
    let ok_cfg = cfg_with(
        PipelineMode::OutboundOnly,
        pair(&endpoints, "wasapi-mic-default", "wasapi-cable-a-render"),
        PipelineEndpointConfig::default(),
    );
    let monitor_ep = ep(&endpoints, "wasapi-cable-a-render");
    let mon_res = RoutingValidator::validate(&ok_cfg, Some(&monitor_ep), &endpoints);
    assert_eq!(
        mon_res
            .expect_err("monitor into active TX cable must be rejected")
            .code
            .as_wire_str(),
        "ERR_FEEDBACK_LOOP"
    );
}

#[test]
fn test_dr003_blocks_two_distinct_asio_drivers() {
    let backend = MockAudioBackend::asio_hybrid_setup();
    let endpoints = backend.list_endpoints(None).expect("list");

    // Two distinct ASIO drivers active at once (XLR input + ASIO4ALL output) -> DR-003 violation.
    let cfg = cfg_with(
        PipelineMode::Bidirectional,
        pair(&endpoints, "asio-focusrite-usb", "wasapi-cable-a-render"),
        pair(&endpoints, "wasapi-cable-b-capture", "asio-other-driver"),
    );
    let res = RoutingValidator::validate(&cfg, None, &endpoints);
    assert_eq!(
        res.expect_err("two ASIO drivers must be rejected")
            .code
            .as_wire_str(),
        "ERR_MULTIPLE_ASIO_DRIVERS"
    );
    assert_eq!(
        RoutingValidator::classify(&cfg, None, &endpoints),
        RoutingValidation::InvalidMultipleAsioDrivers
    );

    // Hybrid ASIO input + WASAPI cable output (single ASIO driver) is explicitly allowed.
    let hybrid = cfg_with(
        PipelineMode::OutboundOnly,
        pair(&endpoints, "asio-focusrite-usb", "wasapi-cable-a-render"),
        PipelineEndpointConfig::default(),
    );
    assert_eq!(
        RoutingValidator::validate(&hybrid, None, &endpoints)
            .expect("hybrid ASIO+WASAPI single driver must validate"),
        RoutingValidation::Valid
    );
}

#[test]
fn test_valid_dual_cable_bidirectional_and_missing_device_classification() {
    let backend = MockAudioBackend::dual_cable_setup();
    let endpoints = backend.list_endpoints(None).expect("list");

    let mut cfg = cfg_with(
        PipelineMode::Bidirectional,
        pair(&endpoints, "wasapi-mic-default", "wasapi-cable-a-render"),
        pair(
            &endpoints,
            "wasapi-cable-b-capture",
            "wasapi-headphones-default",
        ),
    );
    assert_eq!(
        RoutingValidator::validate(&cfg, None, &endpoints).expect("dual cable must validate"),
        RoutingValidation::Valid
    );

    // Missing RX input -> classify as InvalidMissingDevice (US-003 Negative)
    cfg.inbound_rx.input_device = None;
    assert_eq!(
        RoutingValidator::classify(&cfg, None, &endpoints),
        RoutingValidation::InvalidMissingDevice
    );
}
