use std::process::Command as StdCommand;
use std::cell::RefCell;
use std::rc::Rc;

/// Unified abstraction for get/set/watch pattern
/// Similar to "property" or "observable" in other languages
pub struct Property<T: Clone> {
    getter: Box<dyn Fn() -> Result<T, String>>,
    setter: Box<dyn Fn(T) -> Result<(), String>>,
    watchers: Rc<RefCell<Vec<Box<dyn Fn(&T)>>>>,
    cache: RefCell<Option<T>>,
}

impl<T: Clone + PartialEq> Property<T> {
    /// Create a new property with getter and setter closures
    pub fn new(
        getter: impl Fn() -> Result<T, String> + 'static,
        setter: impl Fn(T) -> Result<(), String> + 'static,
    ) -> Self {
        Self {
            getter: Box::new(getter),
            setter: Box::new(setter),
            watchers: Rc::new(RefCell::new(Vec::new())),
            cache: RefCell::new(None),
        }
    }

    /// Get current value
    pub fn get(&self) -> Result<T, String> {
        let value = (self.getter)()?;
        *self.cache.borrow_mut() = Some(value.clone());
        Ok(value)
    }

    /// Set value, notify watchers if changed
    pub fn set(&self, value: T) -> Result<(), String> {
        let old_value = self.cache.borrow().clone();
        
        (self.setter)(value.clone())?;
        *self.cache.borrow_mut() = Some(value.clone());
        
        // Notify watchers if value changed
        if old_value.as_ref() != Some(&value) {
            for watcher in self.watchers.borrow().iter() {
                watcher(&value);
            }
        }
        
        Ok(())
    }

    /// Watch for changes - callback fires on every set() that changes value
    pub fn watch(&self, callback: impl Fn(&T) + 'static) {
        self.watchers.borrow_mut().push(Box::new(callback));
    }

    /// Initialize cache with current value
    pub fn init(&self) -> Result<(), String> {
        let _ = self.get()?;
        Ok(())
    }
}

/// Legacy trait for backward compatibility
pub trait Command {
    type Value;
    fn get(&self) -> Result<Self::Value, String>;
    fn set(&self, value: Self::Value) -> Result<(), String>;
    fn onchange(&self, _callback: Box<dyn Fn(Self::Value)>) -> Result<(), String> {
        Err("onchange not implemented".to_string())
    }
}

/// Pamixer mute command - controls audio mute state
pub struct PamixerMute;

impl PamixerMute {
    pub fn new() -> Self {
        Self
    }
    
    /// Returns a Property abstraction for mute state
    pub fn property() -> Property<bool> {
        Property::new(
            || {
                let output = StdCommand::new("pamixer")
                    .args(["--get-mute"])
                    .output()
                    .map_err(|e| format!("Failed to run pamixer: {}", e))?;

                if !output.status.success() {
                    return Err(format!(
                        "pamixer failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    ));
                }

                let stdout = String::from_utf8_lossy(&output.stdout);
                Ok(stdout.trim() == "true")
            },
            |value| {
                let flag = if value { "--mute" } else { "--unmute" };
                let output = StdCommand::new("pamixer")
                    .arg(flag)
                    .output()
                    .map_err(|e| format!("Failed to run pamixer: {}", e))?;

                if !output.status.success() {
                    return Err(format!(
                        "pamixer failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    ));
                }

                Ok(())
            },
        )
    }
}

impl Command for PamixerMute {
    type Value = bool;

    fn get(&self) -> Result<bool, String> {
        Self::property().get()
    }

    fn set(&self, value: bool) -> Result<(), String> {
        Self::property().set(value)
    }
}

/// Pamixer volume command - controls audio volume (0-100)
pub struct PamixerVolume;

impl PamixerVolume {
    pub fn new() -> Self {
        Self
    }
    
    /// Returns a Property abstraction for volume
    pub fn property() -> Property<u32> {
        Property::new(
            || {
                let output = StdCommand::new("pamixer")
                    .args(["--get-volume"])
                    .output()
                    .map_err(|e| format!("Failed to run pamixer: {}", e))?;

                if !output.status.success() {
                    return Err(format!(
                        "pamixer failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    ));
                }

                let stdout = String::from_utf8_lossy(&output.stdout);
                stdout
                    .trim()
                    .parse::<u32>()
                    .map_err(|e| format!("Failed to parse volume: {}", e))
            },
            |value| {
                let volume = value.clamp(0, 100);
                let output = StdCommand::new("pamixer")
                    .args(["--set-volume", &volume.to_string()])
                    .output()
                    .map_err(|e| format!("Failed to run pamixer: {}", e))?;

                if !output.status.success() {
                    return Err(format!(
                        "pamixer failed: {}",
                        String::from_utf8_lossy(&output.stderr)
                    ));
                }

                Ok(())
            },
        )
    }
}

impl Command for PamixerVolume {
    type Value = u32;

    fn get(&self) -> Result<u32, String> {
        Self::property().get()
    }

    fn set(&self, value: u32) -> Result<(), String> {
        Self::property().set(value)
    }
}

/// Playerctl media player control commands
pub struct Playerctl;

impl Playerctl {
    /// Send a play command
    pub fn play() -> Result<(), String> {
        Self::run_cmd(&["play"])
    }

    /// Send a pause command
    pub fn pause() -> Result<(), String> {
        Self::run_cmd(&["pause"])
    }

    /// Toggle play/pause
    pub fn play_pause() -> Result<(), String> {
        Self::run_cmd(&["play-pause"])
    }

    /// Stop playback
    pub fn stop() -> Result<(), String> {
        Self::run_cmd(&["stop"])
    }

    /// Skip to next track
    pub fn next() -> Result<(), String> {
        Self::run_cmd(&["next"])
    }

    /// Skip to previous track
    pub fn previous() -> Result<(), String> {
        Self::run_cmd(&["previous"])
    }

    /// Get current playback status (Playing, Paused, Stopped)
    pub fn status() -> Result<String, String> {
        let output = StdCommand::new("playerctl")
            .args(["status"])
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

    /// Get volume level (0.0 to 1.0)
    pub fn volume() -> Result<f64, String> {
        let output = StdCommand::new("playerctl")
            .args(["volume"])
            .output()
            .map_err(|e| format!("Failed to run playerctl: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "playerctl failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        stdout
            .trim()
            .parse::<f64>()
            .map_err(|e| format!("Failed to parse volume: {}", e))
    }

    /// Set volume level (0.0 to 1.0)
    pub fn set_volume(level: f64) -> Result<(), String> {
        let level = level.clamp(0.0, 1.0);
        Self::run_cmd(&["volume", &level.to_string()])
    }

    /// List available players
    pub fn list_players() -> Result<Vec<String>, String> {
        let output = StdCommand::new("playerctl")
            .args(["-l", "--list-all"])
            .output()
            .map_err(|e| format!("Failed to run playerctl: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "playerctl failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(stdout.lines().map(|s| s.to_string()).collect())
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

    /// Property abstraction for play/pause status
    pub fn status_property() -> Property<String> {
        Property::new(
            || Self::status(),
            |status| {
                match status.as_str() {
                    "Playing" => Self::play(),
                    "Paused" => Self::pause(),
                    _ => Ok(()),
                }
            },
        )
    }

    /// Property abstraction for volume (0-100)
    pub fn volume_property() -> Property<u32> {
        Property::new(
            || {
                Self::volume().map(|v| (v * 100.0) as u32)
            },
            |value| {
                let level = (value as f64 / 100.0).clamp(0.0, 1.0);
                Self::set_volume(level)
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_property() {
        let prop = Property::new(
            || Ok(42),
            |v| {
                println!("Set: {}", v);
                Ok(())
            },
        );
        
        assert_eq!(prop.get().unwrap(), 42);
        
        let watched = Rc::new(RefCell::new(0));
        let w = watched.clone();
        prop.watch(move |v| {
            *w.borrow_mut() = *v;
        });
        
        prop.set(100).unwrap();
        assert_eq!(*watched.borrow(), 100);
    }
}
