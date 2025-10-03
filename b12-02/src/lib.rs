use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use num_complex::Complex64;

mod base2i;
mod cpu;
mod workloads;
mod router;
mod metrics;

use cpu::VirtualCPU;
use workloads::*;
use router::AdaptiveRouter;
use metrics::EnhancedMetrics;

#[wasm_bindgen]
pub struct TestbedEngine {
    cpu: VirtualCPU,
    router: AdaptiveRouter,
}

#[wasm_bindgen]
impl TestbedEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        console_error_panic_hook::set_once();
        Self {
            cpu: VirtualCPU::new(),
            router: AdaptiveRouter::new(),
        }
    }

    #[wasm_bindgen]
    pub fn run_workload(&mut self, workload_name: &str, size: usize) -> String {
        let metrics = match workload_name {
            "integer" => self.cpu.run_integer_ops(size),
            "fractional" => self.cpu.run_fractional_ops(size),
            "complex" => self.cpu.run_complex_ops(size),
            "fft" => self.cpu.run_fft_workload(size),
            "image_rotation" => self.cpu.run_image_rotation(size),
            _ => EnhancedMetrics::default(),
        };

        serde_json::to_string(&metrics).unwrap()
    }

    #[wasm_bindgen]
    pub fn run_adaptive(&mut self, workload_name: &str, size: usize) -> String {
        let result = self.router.route_workload(&mut self.cpu, workload_name, size);
        serde_json::to_string(&result).unwrap()
    }

    #[wasm_bindgen]
    pub fn get_router_stats(&self) -> String {
        serde_json::to_string(&self.router.get_statistics()).unwrap()
    }
}

#[cfg(target_arch = "wasm32")]
mod console_error_panic_hook {
    use std::panic;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console)]
        fn error(s: &str);
    }

    pub fn set_once() {
        panic::set_hook(Box::new(|info| {
            error(&info.to_string());
        }));
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod console_error_panic_hook {
    pub fn set_once() {}
}
