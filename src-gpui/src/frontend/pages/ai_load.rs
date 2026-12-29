//! The AI page's live figures: which AI programs run
//! (`haskone_core::ai_programs`) and what each uses, with every process it
//! started, read from the app's own process snapshot. Nothing more is
//! sampled. The charts start when the page opens, and have a gap for the
//! time it was closed.

use std::collections::{HashMap, VecDeque};

use haskone_core::ai_programs::{self, Known, Process};

/// Stands for every program together in a chart's key.
pub(super) const ALL: &str = "all";
/// Samples kept: what a chart spans, and a margin (`model::Timeline`).
const KEPT: usize = 72;

/// What a chart shows of a program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Measure {
    Cpu,
    Gpu,
    /// Bytes.
    Memory,
}

impl Measure {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::Memory => "memory",
        }
    }

    /// The series `charts` reads through `AiLoad::points`.
    pub(super) fn key(self, id: &str) -> String {
        format!("ai:{id}:{}", self.name())
    }
}

/// One process as the figures need it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sampled {
    pub process: Process,
    /// Percent of the whole machine.
    pub cpu: f64,
    pub gpu: f64,
    /// Private memory, bytes.
    pub memory: u64,
}

/// An AI program that runs, its processes added up.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Program {
    pub known: Known,
    pub instances: usize,
    pub processes: usize,
    /// Its oldest process and when that started: what "Show" leads to.
    pub pid: u32,
    pub born: i64,
    pub cpu: f64,
    pub gpu: f64,
    pub memory: u64,
}

#[derive(Clone, Debug, Default)]
pub(in crate::frontend) struct AiLoad {
    pub(super) programs: Vec<Program>,
    /// The AI program each process belongs to.
    pub(super) owners: HashMap<u32, Known>,
    /// The charts' samples and when each was taken, by `Measure::key`.
    series: HashMap<String, VecDeque<(f64, Option<f64>)>>,
    /// The snapshot the charts last took a point from.
    seq: Option<u64>,
}

impl AiLoad {
    /// Takes one sample from snapshot `seq`, taken `at` milliseconds since
    /// 1970, `every` so many. The same snapshot again (the stack's servers
    /// changed in between) adds no point.
    pub(super) fn sample(&mut self, sampled: &[Sampled], seq: u64, at: f64, every: f64) {
        let fresh = self.seq != Some(seq);
        self.seq = Some(seq);
        let by_pid: HashMap<u32, &Sampled> = sampled.iter().map(|s| (s.process.pid, s)).collect();
        let processes: Vec<Process> = sampled.iter().map(|s| s.process).collect();
        self.owners.clear();
        self.programs = ai_programs::running(&processes)
            .into_iter()
            .filter_map(|running| {
                let mut program = Program {
                    known: running.known,
                    instances: running.instances,
                    processes: running.pids.len(),
                    pid: *running.pids.first()?,
                    born: running.born,
                    cpu: 0.,
                    gpu: 0.,
                    memory: 0,
                };
                for pid in &running.pids {
                    self.owners.insert(*pid, running.known);
                    if let Some(one) = by_pid.get(pid) {
                        program.cpu += one.cpu;
                        program.gpu += one.gpu;
                        program.memory += one.memory;
                    }
                }
                program.gpu = program.gpu.min(100.);
                Some(program)
            })
            .collect();
        if fresh {
            let mut now: Vec<(&str, f64, f64, f64)> = self
                .programs
                .iter()
                .map(|p| (p.known.id, p.cpu, p.gpu, p.memory as f64))
                .collect();
            let memory = self.memory_now() as f64;
            now.push((ALL, self.cpu_now(), self.gpu_now(), memory));
            let mut keys = Vec::new();
            for (id, cpu, gpu, memory) in now {
                for (measure, value) in [
                    (Measure::Cpu, cpu),
                    (Measure::Gpu, gpu),
                    (Measure::Memory, memory),
                ] {
                    let key = measure.key(id);
                    let points = self.series.entry(key.clone()).or_default();
                    keys.push(key);
                    // Nothing was read while the page was closed.
                    if let Some(&(last, _)) = points.back()
                        && at - last > every * 3.
                    {
                        points.push_back((last + every, None));
                    }
                    points.push_back((at, Some(value)));
                    while points.len() > KEPT {
                        points.pop_front();
                    }
                }
            }
            self.series.retain(|key, _| keys.contains(key));
        }
    }

    /// The samples of `Measure::key`, oldest first; none for other keys.
    pub(in crate::frontend) fn points(&self, key: &str) -> Option<Vec<(f64, Option<f64>)>> {
        Some(self.series.get(key)?.iter().copied().collect())
    }

    pub(super) fn cpu_now(&self) -> f64 {
        self.programs.iter().map(|p| p.cpu).sum()
    }

    pub(super) fn memory_now(&self) -> u64 {
        self.programs.iter().map(|p| p.memory).sum()
    }

    pub(super) fn gpu_now(&self) -> f64 {
        self.programs.iter().map(|p| p.gpu).sum::<f64>().min(100.)
    }

    /// Whether a snapshot has been looked at.
    pub(super) fn sampled(&self) -> bool {
        self.seq.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{ALL, AiLoad, Measure, Process, Sampled, ai_programs};

    fn sampled(pid: u32, ppid: u32, exe: &str, cpu: f64) -> Sampled {
        Sampled {
            process: Process {
                pid,
                ppid,
                born: i64::from(pid),
                known: ai_programs::identify(exe, None, None),
            },
            cpu,
            gpu: 60.,
            memory: 100,
        }
    }

    #[test]
    fn a_program_counts_what_it_started_and_charts_take_a_snapshot_once() {
        let mut load = AiLoad::default();
        assert!(!load.sampled());
        let all = [
            sampled(1, 0, "explorer.exe", 50.),
            sampled(2, 1, "codex.exe", 1.),
            sampled(3, 2, "cargo.exe", 4.),
            sampled(4, 1, "ollama.exe", 2.),
        ];
        load.sample(&all, 1, 1000., 1000.);
        load.sample(&all, 1, 1000., 1000.);
        load.sample(&all, 2, 2000., 1000.);
        assert_eq!(load.programs.len(), 2);
        let codex = &load.programs[0];
        assert_eq!((codex.pid, codex.processes), (2, 2));
        assert!((codex.cpu - 5.).abs() < 1e-9);
        assert_eq!(codex.memory, 200);
        assert!((codex.gpu - 100.).abs() < 1e-9, "never above the whole GPU");
        assert_eq!(load.owners[&3].id, "codex");
        assert!(!load.owners.contains_key(&1));
        assert!((load.cpu_now() - 7.).abs() < 1e-9);
        let all_cpu = Measure::Cpu.key(ALL);
        let codex_cpu = Measure::Cpu.key("codex");
        assert_eq!(
            load.points(&all_cpu).unwrap(),
            [(1000., Some(7.)), (2000., Some(7.))]
        );
        assert_eq!(load.points(&codex_cpu).unwrap().len(), 2);
        assert!(load.points("system.cpu").is_none());
        load.sample(&all[..1], 3, 3000., 1000.);
        assert!(load.programs.is_empty() && load.owners.is_empty());
        assert!(load.points(&codex_cpu).is_none());
        assert_eq!(
            load.points(&all_cpu).unwrap().last(),
            Some(&(3000., Some(0.)))
        );
        // The page was closed for a while.
        load.sample(&all, 9, 9000., 1000.);
        let points = load.points(&all_cpu).unwrap();
        assert_eq!(points[3..], [(4000., None), (9000., Some(7.))]);
    }

    #[test]
    fn charts_keep_a_bounded_number_of_samples() {
        let mut load = AiLoad::default();
        for seq in 0..200u32 {
            load.sample(&[], u64::from(seq), f64::from(seq), 1.);
        }
        assert_eq!(
            load.points(&Measure::Gpu.key(ALL)).unwrap().len(),
            super::KEPT
        );
    }
}
