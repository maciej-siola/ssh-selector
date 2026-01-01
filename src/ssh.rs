use std::{
    collections::HashMap,
    error::Error,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

#[derive(Clone, Debug, Default)]
pub struct HostOverrides {
    pub user: Option<String>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub identity_file: Option<String>,
    pub proxy_command: Option<String>,
    pub proxy_jump: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SshHost {
    pub _id: usize,
    pub _parent_id: Option<usize>,
    pub name: String,
    pub user: String,
    pub host: String,
    pub port: Option<u16>,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub identity_file: Option<String>,
    pub proxy_command: Option<String>,
    pub proxy_jump: Option<String>,
    pub selector_host_refresh_command: Option<String>,
    pub config_source: ConfigSource,
    pub overrides: HostOverrides,
}

#[derive(Clone, Debug)]
pub enum ConfigSource {
    SshConfig,
    Manual,
}

#[derive(Clone, Debug)]
pub enum SshEntry {
    Host(SshHost),
    Folder {
        _id: usize,
        _parent_id: Option<usize>,
        name: String,
        children: Vec<SshEntry>,
    },
}

impl SshEntry {
    pub fn name(&self) -> &str {
        match self {
            SshEntry::Host(host) => &host.name,
            SshEntry::Folder { name, .. } => name,
        }
    }

    pub fn children(&self) -> Option<&Vec<SshEntry>> {
        match self {
            SshEntry::Folder { children, .. } => Some(children),
            SshEntry::Host(_) => None,
        }
    }
}

impl SshHost {
    pub fn new(
        id: usize,
        parent_id: Option<usize>,
        name: &str,
        user: &str,
        host: &str,
        port: Option<u16>,
        description: Option<&str>,
    ) -> Self {
        Self {
            _id: id,
            _parent_id: parent_id,
            name: name.to_string(),
            user: user.to_string(),
            host: host.to_string(),
            port,
            description: description.map(|s| s.to_string()),
            tags: Vec::new(),
            identity_file: None,
            proxy_command: None,
            proxy_jump: None,
            selector_host_refresh_command: None,
            config_source: ConfigSource::Manual,
            overrides: HostOverrides::default(),
        }
    }

    pub fn from_ssh_config(
        id: usize,
        parent_id: Option<usize>,
        name: &str,
        hostname: &str,
        user: Option<&str>,
        port: Option<u16>,
        identity_file: Option<&str>,
        proxy_command: Option<&str>,
        proxy_jump: Option<&str>,
        selector_host_refresh_command: Option<&str>,
    ) -> Self {
        let default_user = whoami::username();
        let user = user.unwrap_or(&default_user);

        // Generate tags based on hostname patterns
        let tags = Vec::new();

        Self {
            _id: id,
            _parent_id: parent_id,
            name: name.to_string(),
            user: user.to_string(),
            host: hostname.to_string(),
            port,
            description: Some(format!("SSH config: {}", name)),
            tags,
            identity_file: identity_file.map(|s| s.to_string()),
            proxy_command: proxy_command.map(|s| s.to_string()),
            proxy_jump: proxy_jump.map(|s| s.to_string()),
            selector_host_refresh_command: selector_host_refresh_command.map(|s| s.to_string()),
            config_source: ConfigSource::SshConfig,
            overrides: HostOverrides::default(),
        }
    }

    pub fn with_tags(mut self, tags: Vec<&str>) -> Self {
        self.tags = tags.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn connection_string(&self) -> String {
        match self.port {
            Some(port) if port != 22 => format!("{}@{}:{}", self.user, self.host, port),
            _ => format!("{}@{}", self.user, self.host),
        }
    }

    pub fn ssh_args(&self) -> Vec<String> {
        let mut args = Vec::new();

        match self.config_source {
            ConfigSource::SshConfig if self.has_overrides() => {
                // For SSH config hosts with overrides, we need to specify overrides explicitly
                // and use the host alias so SSH config is still read for non-overridden values

                // Override user if specified
                if let Some(user) = &self.overrides.user {
                    args.push("-o".to_string());
                    args.push(format!("User={}", user));
                }

                // Override hostname if specified
                if let Some(host) = &self.overrides.host {
                    args.push("-o".to_string());
                    args.push(format!("HostName={}", host));
                }

                // Override port if specified
                if let Some(port) = self.overrides.port {
                    args.push("-o".to_string());
                    args.push(format!("Port={}", port));
                }

                // Override identity file if specified
                if let Some(identity_file) = &self.overrides.identity_file {
                    args.push("-o".to_string());
                    args.push(format!("IdentityFile={}", identity_file));
                }

                // Override proxy command if specified
                if let Some(proxy_command) = &self.overrides.proxy_command {
                    args.push("-o".to_string());
                    args.push(format!("ProxyCommand={}", proxy_command));
                }

                // Override proxy jump if specified
                if let Some(proxy_jump) = &self.overrides.proxy_jump {
                    args.push("-o".to_string());
                    args.push(format!("ProxyJump={}", proxy_jump));
                }

                // Use the config host alias
                args.push(self.name.clone());
            }
            ConfigSource::SshConfig => {
                // No overrides, use SSH config directly
                args.push(self.name.clone());
            }
            ConfigSource::Manual => {
                // Manual hosts: build full command with all options

                // Add port if not default
                if let Some(port) = self.port {
                    if port != 22 {
                        args.push("-p".to_string());
                        args.push(port.to_string());
                    }
                }

                // Add identity file if specified
                if let Some(identity_file) = &self.identity_file {
                    args.push("-i".to_string());
                    args.push(identity_file.clone());
                }

                // Add proxy command if specified
                if let Some(proxy_command) = &self.proxy_command {
                    args.push("-o".to_string());
                    args.push(format!("ProxyCommand={}", proxy_command));
                }

                // Add proxy jump if specified
                if let Some(proxy_jump) = &self.proxy_jump {
                    args.push("-J".to_string());
                    args.push(proxy_jump.clone());
                }

                args.push(self.connection_string());
            }
        }

        args
    }

    fn has_overrides(&self) -> bool {
        self.overrides.user.is_some()
            || self.overrides.host.is_some()
            || self.overrides.port.is_some()
            || self.overrides.identity_file.is_some()
            || self.overrides.proxy_command.is_some()
            || self.overrides.proxy_jump.is_some()
    }
}

pub fn load_ssh_entries() -> Vec<SshEntry> {
    // First, try to load from SSH config
    match parse_ssh_config_tree() {
        Ok(entries) => {
            if entries.is_empty() {
                // If no entries found, add example hosts
                get_example_entries()
            } else {
                entries
            }
        }
        Err(e) => {
            eprintln!("Warning: Could not parse SSH config: {}", e);
            get_example_entries()
        }
    }
}

fn parse_ssh_config_tree() -> Result<Vec<SshEntry>, Box<dyn Error>> {
    let ssh_config_path = get_ssh_config_path()?;

    if !ssh_config_path.exists() {
        return Ok(Vec::new());
    }

    let mut entries = Vec::new();
    parse_config_file(&ssh_config_path, &mut entries, Vec::new(), None)?;

    Ok(entries)
}

fn parse_config_file(
    config_path: &Path,
    entries: &mut Vec<SshEntry>,
    path_stack: Vec<String>,
    parent_id: Option<usize>,
) -> Result<usize, Box<dyn Error>> {
    let content = fs::read_to_string(config_path)?;
    let mut current_hosts = Vec::new();

    let mut current_host: Option<String> = None;
    let mut current_config: HashMap<String, String> = HashMap::new();

    let mut current_id = match parent_id {
        Some(parent_id) => parent_id + 1,
        None => 0,
    };

    for line in content.lines() {
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || (line.starts_with('#') && !line.starts_with("#ssh-selector")) {
            continue;
        }

        // Split by whitespace
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }

        let key = parts[0].to_lowercase();
        let value = parts[1..].join(" ");

        match key.as_str() {
            "include" => {
                // Save current host if exists

                if let Some(host_name) = current_host.take() {
                    if let Some(ssh_host) = create_ssh_host_from_config(
                        current_id,
                        parent_id,
                        &host_name,
                        &current_config,
                    ) {
                        current_hosts.push(SshEntry::Host(ssh_host));
                        current_id += 1;
                    }
                    current_config.clear();
                }

                // Handle include directive
                current_id = handle_include(
                    &value,
                    entries,
                    &path_stack,
                    config_path,
                    current_id,
                    parent_id,
                )
                .unwrap();
            }
            "host" => {
                // Save previous host if exists

                if let Some(host_name) = current_host.take() {
                    if let Some(ssh_host) = create_ssh_host_from_config(
                        current_id,
                        parent_id,
                        &host_name,
                        &current_config,
                    ) {
                        current_hosts.push(SshEntry::Host(ssh_host));
                        current_id += 1;
                    }
                }

                // Start new host (skip wildcards)
                if !value.contains('*') && !value.contains('?') {
                    current_host = Some(value);
                    current_config.clear();
                }
            }
            "hostname" => {
                current_config.insert("hostname".to_string(), value);
            }
            "user" => {
                current_config.insert("user".to_string(), value);
            }
            "port" => {
                current_config.insert("port".to_string(), value);
            }
            "identityfile" => {
                current_config.insert("identityfile".to_string(), value);
            }
            "proxycommand" => {
                current_config.insert("proxycommand".to_string(), value);
            }
            "proxyjump" => {
                current_config.insert("proxyjump".to_string(), value);
            }
            "#ssh-selector_hostrefreshcommand" => {
                current_config.insert("selector_hostrefreshcommand".to_string(), value);
            }
            _ => {
                // Store other options for potential future use
                current_config.insert(key, value);
            }
        }
    }

    // Handle the last host
    if let Some(host_name) = current_host {
        if let Some(ssh_host) =
            create_ssh_host_from_config(current_id, parent_id, &host_name, &current_config)
        {
            current_hosts.push(SshEntry::Host(ssh_host));
            current_id += 1;
        }
    }

    // Add hosts from this file to the entries
    entries.extend(current_hosts);

    Ok(current_id)
}

fn handle_include(
    include_path: &str,
    entries: &mut Vec<SshEntry>,
    path_stack: &[String],
    current_config_path: &Path,
    current_id: usize,
    parent_id: Option<usize>,
) -> Result<usize, Box<dyn Error>> {
    let expanded_path = expand_tilde(include_path);
    let include_path = Path::new(&expanded_path);

    // Make relative paths relative to the current config file
    let include_path = if include_path.is_relative() {
        if let Some(parent) = current_config_path.parent() {
            parent.join(include_path)
        } else {
            include_path.to_path_buf()
        }
    } else {
        include_path.to_path_buf()
    };

    // Check for circular includes
    let include_path_str = include_path.to_string_lossy().to_string();
    if path_stack.contains(&include_path_str) {
        return Err(format!("Circular include detected: {}", include_path_str).into());
    }

    if !include_path.exists() {
        return Ok(current_id); // Silently ignore missing includes
    }

    // Extract folder name from the include path
    let folder_name = include_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown")
        .to_string();

    // Create new path stack
    let mut new_path_stack = path_stack.to_vec();
    new_path_stack.push(include_path_str);

    // Parse the included file
    let mut folder_entries = Vec::new();
    let last_id = parse_config_file(
        &include_path,
        &mut folder_entries,
        new_path_stack,
        Some(current_id),
    )?;

    // Only create folder if there are entries
    if !folder_entries.is_empty() {
        entries.push(SshEntry::Folder {
            _id: current_id,
            _parent_id: parent_id,
            name: folder_name,
            children: folder_entries,
        });
    }

    Ok(last_id)
}

fn get_ssh_config_path() -> Result<PathBuf, Box<dyn Error>> {
    let home_dir = dirs::home_dir().ok_or("Could not find home directory")?;
    Ok(home_dir.join(".ssh").join("config"))
}

fn create_ssh_host_from_config(
    id: usize,
    parent_id: Option<usize>,
    name: &str,
    config: &HashMap<String, String>,
) -> Option<SshHost> {
    // Use hostname if specified, otherwise use the host name
    let hostname = config.get("hostname").map(|s| s.as_str()).unwrap_or(name);

    let user = config.get("user").map(|s| s.as_str());

    let port = config.get("port").and_then(|p| p.parse::<u16>().ok());

    let identity_file = config.get("identityfile").map(|s| expand_tilde(s));

    let proxy_command = config.get("proxycommand").map(|s| s.as_str());

    let proxy_jump = config.get("proxyjump").map(|s| s.as_str());

    let selector_host_refresh_command = config
        .get("selector_hostrefreshcommand")
        .map(|s| s.as_str());

    Some(SshHost::from_ssh_config(
        id,
        parent_id,
        name,
        hostname,
        user,
        port,
        identity_file.as_deref(),
        proxy_command,
        proxy_jump,
        selector_host_refresh_command,
    ))
}

fn expand_tilde(path: &str) -> String {
    if path.starts_with("~/") {
        if let Some(home_dir) = dirs::home_dir() {
            return path.replace("~", &home_dir.to_string_lossy());
        }
    }
    path.to_string()
}

fn get_example_entries() -> Vec<SshEntry> {
    vec![
        SshEntry::Folder {
            _id: 0,
            _parent_id: None,
            name: "Production".to_string(),
            children: vec![
                SshEntry::Host(
                    SshHost::new(
                        1,
                        Some(0),
                        "Web Server",
                        "ubuntu",
                        "prod-web.example.com",
                        Some(22),
                        Some("Main production web server"),
                    )
                    .with_tags(vec!["production", "web", "critical"]),
                ),
                SshEntry::Host(
                    SshHost::new(
                        2,
                        Some(0),
                        "Database",
                        "postgres",
                        "prod-db.example.com",
                        Some(5432),
                        Some("Production database"),
                    )
                    .with_tags(vec!["production", "database", "critical"]),
                ),
            ],
        },
        SshEntry::Folder {
            _id: 3,
            _parent_id: None,
            name: "Development".to_string(),
            children: vec![
                SshEntry::Host(
                    SshHost::new(
                        4,
                        Some(3),
                        "Dev Server",
                        "dev",
                        "dev.example.com",
                        None,
                        Some("Development environment"),
                    )
                    .with_tags(vec!["development", "testing"]),
                ),
                SshEntry::Host(
                    SshHost::new(
                        5,
                        Some(3),
                        "Test DB",
                        "postgres",
                        "dev-db.example.com",
                        Some(5432),
                        Some("Development database"),
                    )
                    .with_tags(vec!["development", "database"]),
                ),
            ],
        },
        SshEntry::Host(
            SshHost::new(
                6,
                None,
                "Local VM",
                "user",
                "192.168.1.100",
                Some(22),
                Some("Local virtual machine"),
            )
            .with_tags(vec!["local", "vm"]),
        ),
    ]
}

pub fn start_ssh_session(host: &SshHost) -> Result<(), Box<dyn Error>> {
    println!(
        "🚀 Connecting to {} ({})...",
        host.name,
        host.connection_string()
    );

    let mut cmd = Command::new("ssh");
    cmd.args(&host.ssh_args());

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let _error = cmd.exec();
        // This line is only reached if exec fails
        return Err("Failed to exec ssh".into());
    }

    #[cfg(not(unix))]
    {
        let status = cmd.status()?;
        if !status.success() {
            return Err("SSH command failed".into());
        }
        Ok(())
    }
}

pub fn refresh_host_address_start(host: &SshHost) -> Result<Child, Box<dyn Error>> {
    let refresh_command = host
        .selector_host_refresh_command
        .as_ref()
        .ok_or("No refresh command configured for this host")?;

    let parts: Vec<&str> = refresh_command.split_whitespace().collect();
    if parts.is_empty() {
        return Err("Refresh command is empty".into());
    }

    let child = Command::new(parts[0])
        .args(&parts[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    Ok(child)
}

pub fn refresh_host_address_poll(child: &mut Child) -> Result<Option<String>, Box<dyn Error>> {
    match child.try_wait()? {
        None => Ok(None),

        Some(status) => {
            if !status.success() {
                let mut stderr = String::new();
                if let Some(mut out) = child.stderr.take() {
                    out.read_to_string(&mut stderr)?;
                }
                return Err(format!("Refresh command failed: {}", stderr).into());
            }

            let mut stdout = String::new();
            if let Some(mut out) = child.stdout.take() {
                out.read_to_string(&mut stdout)?;
            }

            let new_address = stdout.trim().to_string();
            if new_address.is_empty() {
                return Err("Refresh command returned empty result".into());
            }

            Ok(Some(new_address))
        }
    }
}
