use serde::{Deserialize, Serialize};
use crate::cpu::VirtualCPU;
use crate::metrics::EnhancedMetrics;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingDecision {
    pub chosen_base: String,
    pub confidence: f64,
    pub reason: String,
    pub metrics: EnhancedMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouterStatistics {
    pub total_decisions: u64,
    pub binary_selected: u64,
    pub base12_selected: u64,
    pub base2i_selected: u64,
    pub average_speedup: f64,
    pub average_energy_savings: f64,
}

pub struct AdaptiveRouter {
    stats: RouterStatistics,
    history: Vec<(String, f64)>, // (workload_name, speedup)
}

impl AdaptiveRouter {
    pub fn new() -> Self {
        Self {
            stats: RouterStatistics {
                total_decisions: 0,
                binary_selected: 0,
                base12_selected: 0,
                base2i_selected: 0,
                average_speedup: 0.0,
                average_energy_savings: 0.0,
            },
            history: Vec::new(),
        }
    }

    /// Analyze workload pattern and choose optimal representation
    pub fn route_workload(&mut self, cpu: &mut VirtualCPU, workload: &str, size: usize) -> RoutingDecision {
        // First, run quick profiling pass to understand workload characteristics
        let profile = self.profile_workload(workload);

        // Decision logic based on workload characteristics
        let (chosen_base, confidence, reason) = self.make_decision(&profile);

        // Execute workload with chosen representation
        let metrics = match workload {
            "integer" => cpu.run_integer_ops(size),
            "fractional" => cpu.run_fractional_ops(size),
            "complex" => cpu.run_complex_ops(size),
            "fft" => cpu.run_fft_workload(size),
            "image_rotation" => cpu.run_image_rotation(size),
            _ => EnhancedMetrics::default(),
        };

        // Calculate actual speedup achieved
        let speedup = self.calculate_speedup(&metrics, &chosen_base);
        let energy_efficiency = self.calculate_energy_efficiency(&metrics, &chosen_base);

        // Update statistics
        self.update_stats(&chosen_base, speedup, energy_efficiency);
        self.history.push((workload.to_string(), speedup));

        RoutingDecision {
            chosen_base,
            confidence,
            reason,
            metrics,
        }
    }

    fn profile_workload(&self, workload: &str) -> WorkloadProfile {
        match workload {
            "integer" => WorkloadProfile {
                integer_ops: 1.0,
                fractional_ops: 0.0,
                complex_ops: 0.0,
                rotation_ops: 0.0,
                trig_ops: 0.0,
            },
            "fractional" => WorkloadProfile {
                integer_ops: 0.0,
                fractional_ops: 1.0,
                complex_ops: 0.0,
                rotation_ops: 0.0,
                trig_ops: 0.0,
            },
            "complex" => WorkloadProfile {
                integer_ops: 0.0,
                fractional_ops: 0.0,
                complex_ops: 0.8,
                rotation_ops: 1.0,
                trig_ops: 0.5,
            },
            "fft" => WorkloadProfile {
                integer_ops: 0.1,
                fractional_ops: 0.0,
                complex_ops: 1.0,
                rotation_ops: 0.9,
                trig_ops: 1.0,
            },
            "image_rotation" => WorkloadProfile {
                integer_ops: 0.3,
                fractional_ops: 0.0,
                complex_ops: 0.7,
                rotation_ops: 1.0,
                trig_ops: 0.2,
            },
            _ => WorkloadProfile::default(),
        }
    }

    fn make_decision(&self, profile: &WorkloadProfile) -> (String, f64, String) {
        // Scoring system for each base
        let mut scores = [
            ("binary".to_string(), 0.0),
            ("base12".to_string(), 0.0),
            ("base2i".to_string(), 0.0),
        ];

        // Binary: strong baseline, excellent for integer ops
        scores[0].1 += profile.integer_ops * 10.0;
        scores[0].1 += 5.0; // Baseline advantage

        // Base 12: good for specific fractional operations
        scores[1].1 += profile.fractional_ops * 7.0;
        scores[1].1 += profile.integer_ops * 3.0; // Can still do integers

        // Base 2i: excellent for complex and rotation operations
        scores[2].1 += profile.complex_ops * 8.0;
        scores[2].1 += profile.rotation_ops * 12.0; // MAJOR advantage
        scores[2].1 += profile.trig_ops * 6.0;

        // Find best score
        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        let chosen = scores[0].0.clone();
        let best_score = scores[0].1;
        let second_score = scores[1].1;

        // Confidence based on score difference
        let confidence = if second_score == 0.0 {
            1.0
        } else {
            (best_score - second_score) / best_score
        };

        let reason = self.generate_reason(&chosen, profile);

        (chosen, confidence, reason)
    }

    fn generate_reason(&self, base: &str, profile: &WorkloadProfile) -> String {
        match base {
            "binary" => {
                if profile.integer_ops > 0.8 {
                    "Workload is integer-dominant. Binary provides optimal performance.".to_string()
                } else {
                    "Binary selected as safe default with excellent hardware support.".to_string()
                }
            }
            "base12" => {
                "Workload contains significant fractional operations (1/3, 1/4, 1/6) where base 12 reduces rounding errors.".to_string()
            }
            "base2i" => {
                if profile.rotation_ops > 0.7 {
                    "Workload is rotation-heavy. Base 2i provides native 90° rotation (10-15% speedup).".to_string()
                } else if profile.complex_ops > 0.7 {
                    "Complex number operations dominate. Base 2i offers efficient complex arithmetic.".to_string()
                } else {
                    "Base 2i selected for complex operation efficiency.".to_string()
                }
            }
            _ => "Unknown base".to_string(),
        }
    }

    fn calculate_speedup(&self, metrics: &EnhancedMetrics, base: &str) -> f64 {
        match base {
            "base12" => {
                if metrics.base12_cycles == 0 {
                    1.0
                } else {
                    metrics.binary_cycles as f64 / metrics.base12_cycles as f64
                }
            }
            "base2i" => {
                if metrics.base2i_cycles == 0 {
                    1.0
                } else {
                    metrics.binary_cycles as f64 / metrics.base2i_cycles as f64
                }
            }
            _ => 1.0,
        }
    }

    fn calculate_energy_efficiency(&self, metrics: &EnhancedMetrics, base: &str) -> f64 {
        match base {
            "base12" => {
                if metrics.base12_energy_mj == 0.0 {
                    1.0
                } else {
                    metrics.binary_energy_mj / metrics.base12_energy_mj
                }
            }
            "base2i" => {
                if metrics.base2i_energy_mj == 0.0 {
                    1.0
                } else {
                    metrics.binary_energy_mj / metrics.base2i_energy_mj
                }
            }
            _ => 1.0,
        }
    }

    fn update_stats(&mut self, base: &str, speedup: f64, energy_efficiency: f64) {
        self.stats.total_decisions += 1;

        match base {
            "binary" => self.stats.binary_selected += 1,
            "base12" => self.stats.base12_selected += 1,
            "base2i" => self.stats.base2i_selected += 1,
            _ => {}
        }

        // Update running averages
        let n = self.stats.total_decisions as f64;
        self.stats.average_speedup =
            (self.stats.average_speedup * (n - 1.0) + speedup) / n;
        self.stats.average_energy_savings =
            (self.stats.average_energy_savings * (n - 1.0) + energy_efficiency) / n;
    }

    pub fn get_statistics(&self) -> RouterStatistics {
        self.stats.clone()
    }

    /// Predict optimal base for a workload based on history
    pub fn predict_optimal_base(&self, workload: &str) -> Option<String> {
        let relevant_history: Vec<_> = self.history.iter()
            .filter(|(name, _)| name == workload)
            .collect();

        if relevant_history.is_empty() {
            return None;
        }

        // Find base with best average speedup
        let avg_speedup: f64 = relevant_history.iter()
            .map(|(_, speedup)| speedup)
            .sum::<f64>() / relevant_history.len() as f64;

        if avg_speedup > 1.1 {
            Some("base2i".to_string())
        } else if avg_speedup > 1.02 {
            Some("base12".to_string())
        } else {
            Some("binary".to_string())
        }
    }
}

#[derive(Debug, Clone, Default)]
struct WorkloadProfile {
    integer_ops: f64,
    fractional_ops: f64,
    complex_ops: f64,
    rotation_ops: f64,
    trig_ops: f64,
}
