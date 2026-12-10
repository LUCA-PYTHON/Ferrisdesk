use crate::commands::{build_command, exit_result, start_error};
use crate::variables::ShellVariables;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Stdio};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

const GRACE: Duration = Duration::from_millis(500);

pub struct RunningProgram {
    pub name: String,
    child: Child,
    lines: Receiver<String>,
    stopped: bool,
    ended_at: Option<Instant>,
}

fn read_lines(source: impl Read + Send + 'static, sender: Sender<String>) {
    thread::spawn(move || {
        let reader = BufReader::new(source);
        for line in reader.split(b'\n') {
            let Ok(bytes) = line else {
                break;
            };

            let text = String::from_utf8_lossy(&bytes);
            if sender
                .send(text.trim_end_matches('\r').to_string())
                .is_err()
            {
                break;
            }
        }
    });
}

impl RunningProgram {
    pub fn start(
        name: &str,
        args: &[&str],
        state: &ShellVariables,
    ) -> Result<RunningProgram, String> {
        let mut command = build_command(name, args, state);
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn().map_err(|e| start_error(name, e))?;

        let (sender, lines) = mpsc::channel();
        if let Some(stdout) = child.stdout.take() {
            read_lines(stdout, sender.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            read_lines(stderr, sender);
        }
        Ok(RunningProgram {
            name: name.to_string(),
            child,
            lines,
            stopped: false,
            ended_at: None,
        })
    }

    pub fn poll(&mut self, new_lines: &mut Vec<String>) -> Option<Result<(), String>> {
        let all_read = loop {
            match self.lines.try_recv() {
                Ok(line) => new_lines.push(line),
                Err(TryRecvError::Empty) => break false,
                Err(TryRecvError::Disconnected) => break true,
            }
        };

        let status = match self.child.try_wait() {
            Ok(Some(status)) => status,
            Ok(None) => return None,
            Err(e) => return Some(Err(format!("{}: {}", self.name, e))),
        };

        let ended_at = *self.ended_at.get_or_insert_with(Instant::now);
        if all_read || self.stopped || ended_at.elapsed() > GRACE {
            Some(exit_result(status))
        } else {
            None
        }
    }

    pub fn stop(&mut self) {
        self.stopped = true;
        let _ = self.child.kill();
    }
}

impl Drop for RunningProgram {
    fn drop(&mut self) {
        if let Ok(None) = self.child.try_wait() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
