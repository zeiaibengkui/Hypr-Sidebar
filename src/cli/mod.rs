use std::process::Command as StdCommand;

/// Playerctl media player control commands
pub struct Playerctl;

impl Playerctl {
    /// Toggle play/pause
    pub fn play_pause() -> Result<(), String> {
        Self::run_cmd(&["play-pause"])
    }

    /// Skip to previous track
    pub fn previous() -> Result<(), String> {
        Self::run_cmd(&["previous"])
    }

    /// Skip to next track
    pub fn next() -> Result<(), String> {
        Self::run_cmd(&["next"])
    }

    /// Get metadata for a specific key (title, artist, album, etc.)
    pub fn metadata(key: &str) -> Result<String, String> {
        let output = StdCommand::new("playerctl")
            .args(["metadata", key])
            .output()
            .map_err(|e| format!("Failed to run playerctl: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "playerctl failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    fn run_cmd(args: &[&str]) -> Result<(), String> {
        let output = StdCommand::new("playerctl")
            .args(args)
            .output()
            .map_err(|e| format!("Failed to run playerctl: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "playerctl failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        Ok(())
    }
}