use ratatui::widgets::ListState;
use std::error::Error;
use std::process::Child;

use crate::ssh::{SshEntry, SshHost, load_ssh_entries, start_ssh_session};
use crate::utils::copy_to_clipboard;

#[derive(Clone)]
pub struct EditableHost {
    pub original: SshHost,
    pub name: String,
    pub user: String,
    pub host: String,
    pub port: String,
    pub identity_file: String,
    pub proxy_command: String,
    pub proxy_jump: String,
    pub description: String,
}

impl EditableHost {
    pub fn from_ssh_host(host: &SshHost) -> Self {
        Self {
            original: host.clone(),
            name: host.name.clone(),
            user: host.user.clone(),
            host: host.host.clone(),
            port: host.port.map_or("22".to_string(), |p| p.to_string()),
            identity_file: host.identity_file.clone().unwrap_or_default(),
            proxy_command: host.proxy_command.clone().unwrap_or_default(),
            proxy_jump: host.proxy_jump.clone().unwrap_or_default(),
            description: host.description.clone().unwrap_or_default(),
        }
    }

    pub fn to_ssh_host(&self) -> SshHost {
        let mut host = self.original.clone();
        // Update visible values from the form
        host.name = self.name.clone();
        host.user = self.user.clone();
        host.host = self.host.clone();
        host.port = self.port.parse().ok();
        host.identity_file = if self.identity_file.is_empty() {
            None
        } else {
            Some(self.identity_file.clone())
        };
        host.proxy_command = if self.proxy_command.is_empty() {
            None
        } else {
            Some(self.proxy_command.clone())
        };
        host.proxy_jump = if self.proxy_jump.is_empty() {
            None
        } else {
            Some(self.proxy_jump.clone())
        };
        host.description = if self.description.is_empty() {
            None
        } else {
            Some(self.description.clone())
        };

        // Compute overrides: only set overrides for values that differ from the original
        // User
        if self.user != self.original.user {
            host.overrides.user = Some(self.user.clone());
        } else {
            host.overrides.user = None;
        }
        // Hostname/IP
        if self.host != self.original.host {
            host.overrides.host = Some(self.host.clone());
        } else {
            host.overrides.host = None;
        }
        // Port
        let new_port: Option<u16> = self.port.parse().ok();
        if new_port != self.original.port {
            host.overrides.port = new_port;
        } else {
            host.overrides.port = None;
        }
        // Identity file
        let new_identity = if self.identity_file.is_empty() {
            None
        } else {
            Some(self.identity_file.clone())
        };
        if new_identity != self.original.identity_file {
            host.overrides.identity_file = new_identity;
        } else {
            host.overrides.identity_file = None;
        }
        // ProxyCommand
        let new_proxy_cmd = if self.proxy_command.is_empty() {
            None
        } else {
            Some(self.proxy_command.clone())
        };
        if new_proxy_cmd != self.original.proxy_command {
            host.overrides.proxy_command = new_proxy_cmd;
        } else {
            host.overrides.proxy_command = None;
        }
        // ProxyJump
        let new_proxy_jump = if self.proxy_jump.is_empty() {
            None
        } else {
            Some(self.proxy_jump.clone())
        };
        if new_proxy_jump != self.original.proxy_jump {
            host.overrides.proxy_jump = new_proxy_jump;
        } else {
            host.overrides.proxy_jump = None;
        }

        host
    }
}

#[derive(PartialEq)]
pub enum EditField {
    Name,
    User,
    Host,
    Port,
    IdentityFile,
    ProxyCommand,
    ProxyJump,
    Description,
}

pub struct App {
    pub entries: Vec<SshEntry>,
    pub current_path: Vec<String>,
    pub list_state: ListState,
    pub show_help: bool,
    pub show_details: bool,
    pub show_group: bool,
    pub edit_mode: bool,
    pub editable_host: Option<EditableHost>,
    pub edit_field: EditField,
    pub edit_cursor: usize,
    pub show_host_refresh_window: bool,
    pub host_refresh_process: Option<Child>,
    pub refresh_started: bool,
}

impl App {
    pub fn new() -> App {
        let entries = load_ssh_entries();
        let mut list_state = ListState::default();
        if !entries.is_empty() {
            list_state.select(Some(0));
        }

        App {
            entries,
            current_path: Vec::new(),
            list_state,
            show_help: false,
            show_details: false,
            show_group: false,
            edit_mode: false,
            editable_host: None,
            edit_field: EditField::Name,
            edit_cursor: 0,
            show_host_refresh_window: false,
            host_refresh_process: None,
            refresh_started: false,
        }
    }

    pub fn current_entries(&self) -> &Vec<SshEntry> {
        let mut current = &self.entries;

        for path_part in &self.current_path {
            if let Some(entry) = current.iter().find(|e| e.name() == path_part) {
                if let Some(children) = entry.children() {
                    current = children;
                } else {
                    break;
                }
            }
        }

        current
    }

    pub fn previous_entries(&self) -> &Vec<SshEntry> {
        let mut current = &self.entries;

        for path_part in &self.current_path[..self.current_path.len() - 1] {
            if let Some(entry) = current.iter().find(|e| e.name() == path_part) {
                if let Some(children) = entry.children() {
                    current = children;
                } else {
                    break;
                }
            }
        }

        current
    }

    pub fn next(&mut self) {
        let current_entries = self.current_entries();
        if current_entries.is_empty() {
            return;
        }

        let i = match self.list_state.selected() {
            Some(i) => {
                if i >= current_entries.len() - 1 {
                    0
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn previous(&mut self) {
        let current_entries = self.current_entries();
        if current_entries.is_empty() {
            return;
        }

        let i = match self.list_state.selected() {
            Some(i) => {
                if i == 0 {
                    current_entries.len() - 1
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    pub fn selected_entry(&self) -> Option<&SshEntry> {
        let current_entries = self.current_entries();
        self.list_state
            .selected()
            .and_then(|i| current_entries.get(i))
    }

    pub fn selected_host(&self) -> Option<&SshHost> {
        match self.selected_entry() {
            Some(SshEntry::Host(host)) => Some(host),
            _ => None,
        }
    }

    pub fn enter_selected(&mut self) -> bool {
        if let Some(entry) = self.selected_entry() {
            match entry {
                SshEntry::Folder { name, .. } => {
                    self.current_path.push(name.clone());
                    self.list_state.select(Some(0));
                    self.show_group = true;
                    true
                }
                SshEntry::Host(_) => false,
            }
        } else {
            false
        }
    }

    pub fn go_back(&mut self) -> bool {
        if !self.current_path.is_empty() {
            self.current_path.pop();
            self.list_state.select(Some(0));
            self.show_group = false;
            true
        } else {
            false
        }
    }

    pub fn start_edit_mode(&mut self) {
        if let Some(host) = self.selected_host() {
            self.editable_host = Some(EditableHost::from_ssh_host(host));
            self.edit_mode = true;
            self.edit_field = EditField::Name;
            self.edit_cursor = 0;
        }
    }

    pub fn exit_edit_mode(&mut self) {
        self.edit_mode = false;
        self.editable_host = None;
        self.edit_cursor = 0;
    }

    pub fn next_edit_field(&mut self) {
        self.edit_field = match self.edit_field {
            EditField::Name => EditField::User,
            EditField::User => EditField::Host,
            EditField::Host => EditField::Port,
            EditField::Port => EditField::IdentityFile,
            EditField::IdentityFile => EditField::ProxyCommand,
            EditField::ProxyCommand => EditField::ProxyJump,
            EditField::ProxyJump => EditField::Description,
            EditField::Description => EditField::Name,
        };
        self.update_cursor_position();
    }

    pub fn previous_edit_field(&mut self) {
        self.edit_field = match self.edit_field {
            EditField::Name => EditField::Description,
            EditField::User => EditField::Name,
            EditField::Host => EditField::User,
            EditField::Port => EditField::Host,
            EditField::IdentityFile => EditField::Port,
            EditField::ProxyCommand => EditField::IdentityFile,
            EditField::ProxyJump => EditField::ProxyCommand,
            EditField::Description => EditField::ProxyJump,
        };
        self.update_cursor_position();
    }

    pub fn update_cursor_position(&mut self) {
        if let Some(host) = &self.editable_host {
            let field_value = match self.edit_field {
                EditField::Name => &host.name,
                EditField::User => &host.user,
                EditField::Host => &host.host,
                EditField::Port => &host.port,
                EditField::IdentityFile => &host.identity_file,
                EditField::ProxyCommand => &host.proxy_command,
                EditField::ProxyJump => &host.proxy_jump,
                EditField::Description => &host.description,
            };
            self.edit_cursor = field_value.len();
        }
    }

    pub fn current_field_value(&self) -> &str {
        if let Some(host) = &self.editable_host {
            match self.edit_field {
                EditField::Name => &host.name,
                EditField::User => &host.user,
                EditField::Host => &host.host,
                EditField::Port => &host.port,
                EditField::IdentityFile => &host.identity_file,
                EditField::ProxyCommand => &host.proxy_command,
                EditField::ProxyJump => &host.proxy_jump,
                EditField::Description => &host.description,
            }
        } else {
            ""
        }
    }

    pub fn insert_char(&mut self, c: char) {
        if let Some(host) = &mut self.editable_host {
            let field_value = match self.edit_field {
                EditField::Name => &mut host.name,
                EditField::User => &mut host.user,
                EditField::Host => &mut host.host,
                EditField::Port => &mut host.port,
                EditField::IdentityFile => &mut host.identity_file,
                EditField::ProxyCommand => &mut host.proxy_command,
                EditField::ProxyJump => &mut host.proxy_jump,
                EditField::Description => &mut host.description,
            };
            field_value.insert(self.edit_cursor, c);
            self.edit_cursor += 1;
        }
    }

    pub fn delete_char(&mut self) {
        if let Some(host) = &mut self.editable_host {
            let field_value = match self.edit_field {
                EditField::Name => &mut host.name,
                EditField::User => &mut host.user,
                EditField::Host => &mut host.host,
                EditField::Port => &mut host.port,
                EditField::IdentityFile => &mut host.identity_file,
                EditField::ProxyCommand => &mut host.proxy_command,
                EditField::ProxyJump => &mut host.proxy_jump,
                EditField::Description => &mut host.description,
            };
            if self.edit_cursor > 0 {
                field_value.remove(self.edit_cursor - 1);
                self.edit_cursor -= 1;
            }
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.edit_cursor > 0 {
            self.edit_cursor -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let field_len = self.current_field_value().len();
        if self.edit_cursor < field_len {
            self.edit_cursor += 1;
        }
    }

    pub fn connect_to_selected(&self) -> Result<(), Box<dyn Error>> {
        if let Some(host) = self.selected_host() {
            start_ssh_session(host)?;
        }
        Ok(())
    }

    pub fn connect_with_edited_settings(&self) -> Result<(), Box<dyn Error>> {
        if let Some(editable_host) = &self.editable_host {
            let host = editable_host.to_ssh_host();
            start_ssh_session(&host)?;
        }
        Ok(())
    }

    pub fn save_edited_settings(&self) -> Result<(), Box<dyn Error>> {
        if let Some(_editable_host) = &self.editable_host {
            // TODO: Implement saving back to SSH config files
            // This is a complex operation that would require:
            // 1. Parsing the original config file
            // 2. Finding the correct Host section
            // 3. Updating the values
            // 4. Writing back to the file
            // For now, we'll just show a message
            println!("💾 Save to config functionality not yet implemented");
            println!("📋 You can copy the SSH command and use it manually");
        }
        Ok(())
    }

    pub fn copy_selected_to_clipboard(&self) -> Result<(), Box<dyn Error>> {
        if let Some(host) = self.selected_host() {
            let ssh_command = format!("ssh {}", host.ssh_args().join(" "));
            if copy_to_clipboard(&ssh_command) {
                println!("✅ SSH command copied to clipboard:");
                println!("   {}", ssh_command);
                println!("\n💡 Now you can paste it anywhere with Ctrl+V or Ctrl+Shift+V");
            } else {
                println!("❌ Failed to copy to clipboard. Please install wl-clipboard or xclip:");
                println!("   sudo dnf install wl-clipboard    # For Wayland");
                println!("   sudo dnf install xclip           # For X11");
                println!("\n📋 SSH command (copy manually):");
                println!("   {}", ssh_command);
            }
        }
        Ok(())
    }

    pub fn copy_edited_to_clipboard(&self) -> Result<(), Box<dyn Error>> {
        if let Some(editable_host) = &self.editable_host {
            let host = editable_host.to_ssh_host();
            let ssh_command = format!("ssh {}", host.ssh_args().join(" "));
            if copy_to_clipboard(&ssh_command) {
                println!("✅ SSH command (with edits) copied to clipboard:");
                println!("   {}", ssh_command);
                println!("\n💡 Now you can paste it anywhere with Ctrl+V or Ctrl+Shift+V");
            } else {
                println!("❌ Failed to copy to clipboard. Please install wl-clipboard or xclip:");
                println!("   sudo dnf install wl-clipboard    # For Wayland");
                println!("   sudo dnf install xclip           # For X11");
                println!("\n📋 SSH command (with edits) - copy manually:");
                println!("   {}", ssh_command);
            }
        }
        Ok(())
    }

    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    pub fn toggle_details(&mut self) {
        self.show_details = !self.show_details;
    }

    pub fn current_path_string(&self) -> String {
        if self.current_path.is_empty() {
            "SSH Hosts".to_string()
        } else {
            format!("SSH Hosts > {}", self.current_path.join(" > "))
        }
    }

    pub fn refresh_selected_host(&mut self) -> Result<Option<String>, Box<dyn Error>> {
        match self.host_refresh_process.as_mut() {
            Some(mut child) => match crate::ssh::refresh_host_address_poll(&mut child) {
                Ok(Some(new_address)) => {
                    self.update_host_address(&new_address)?;

                    Ok(Some(new_address))
                }
                Ok(result) => Ok(result),
                Err(error) => Err(error),
            },
            None => {
                let selected_host = self.selected_host().ok_or("No host selected")?;

                // Check if refresh command is available
                if selected_host.selector_host_refresh_command.is_none() {
                    return Err("No refresh command configured for this host".into());
                }

                // Execute the refresh command
                let child = crate::ssh::refresh_host_address_start(selected_host)?;
                self.host_refresh_process = Some(child);

                Ok(None)
            }
        }
    }
    fn update_host_address(&mut self, new_address: &str) -> Result<(), Box<dyn Error>> {
        let selected_index = self.list_state.selected().ok_or("No item selected")?;

        // Navigate to the current entries and update the host
        let mut current = &mut self.entries;

        // Navigate through the path to get to the current level
        for path_part in &self.current_path {
            let entry_index = current
                .iter()
                .position(|e| e.name() == path_part)
                .ok_or("Failed to navigate to current path")?;

            if let SshEntry::Folder { children, .. } = &mut current[entry_index] {
                current = children;
            } else {
                return Err("Path element is not a folder".into());
            }
        }

        // Update the selected host
        if let Some(SshEntry::Host(host)) = current.get_mut(selected_index) {
            host.host = new_address.to_string();
            // Ensure the connection uses the refreshed address even for SSH-config hosts
            host.overrides.host = Some(new_address.to_string());
            Ok(())
        } else {
            Err("Selected entry is not a host".into())
        }
    }
}
