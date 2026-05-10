use std::time::Instant;

use cpu_time::ProcessTime;

pub struct Timers {
    cpu: ProcessTime,
    wall: Instant,
}

impl Timers {
    pub fn start() -> Self {
        Self {
            wall: Instant::now(),
            cpu: ProcessTime::now(),
        }
    }

    pub fn query(&self) -> OneTimerResult {
        OneTimerResult {
            cpu_sec: self.cpu.elapsed().as_secs_f64(),
            wall_sec: self.wall.elapsed().as_secs_f64(),
        }
    }
}

pub struct OneTimerResult {
    pub cpu_sec: f64,
    pub wall_sec: f64,
}

#[derive(Debug)]
pub struct OneCounter(usize);

impl OneCounter {
    pub fn new() -> Self {
        Self(0)
    }
    pub fn _new_with(i: usize) -> Self {
        Self(i)
    }
    pub fn incr(&mut self) {
        self.0 += 1
    }
    pub fn get(&self) -> usize {
        self.0
    }
    pub fn _get_then_incr(&mut self) -> usize {
        let ret = self.0;
        self.0 += 1;
        ret
    }
    pub fn _incr_then_get(&mut self) -> usize {
        self.0 += 1;
        self.0
    }
    pub fn add(&mut self, i: usize) {
        self.0 += i;
    }
    pub fn _get_then_add(&mut self, i: usize) -> usize {
        let ret = self.0;
        self.0 += i;
        ret
    }
    pub fn _add_then_get(&mut self, i: usize) -> usize {
        self.0 += i;
        self.0
    }
    pub fn reset(&mut self) {
        self.0 = 0
    }
}
