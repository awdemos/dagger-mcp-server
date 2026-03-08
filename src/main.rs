#![allow(dead_code)]

use anyhow::Result;
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerInfo},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;
use std::process::Command;
use tracing_subscriber::{self, EnvFilter};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ModuleFunctionArgs {
    #[schemars(description = "Path to the dagger module")]
    pub module: String,
    #[schemars(description = "Function name to call")]
    pub function: String,
    #[schemars(description = "Optional function arguments as JSON string")]
    pub args: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BuildArgs {
    #[schemars(description = "Path to the dagger module")]
    pub module: String,
    #[schemars(description = "Build function name")]
    pub function: String,
    #[schemars(description = "Optional registry target to push image")]
    pub push_target: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct QueryArgs {
    #[schemars(description = "GraphQL query string")]
    pub query: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ShellArgs {
    #[schemars(description = "Shell command to execute")]
    pub command: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct InitArgs {
    #[schemars(description = "Module name")]
    pub name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GoArgs {
    #[schemars(description = "Arguments to pass to go run main.go")]
    pub args: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DaggerServer {
    tool_router: ToolRouter<Self>,
}

impl DaggerServer {
    fn run_dagger(args: &[&str]) -> (bool, String, String) {
        match Command::new("dagger").args(args).output() {
            Ok(output) => (
                output.status.success(),
                String::from_utf8_lossy(&output.stdout).to_string(),
                String::from_utf8_lossy(&output.stderr).to_string(),
            ),
            Err(e) => {
                if e.kind() == std::io::ErrorKind::NotFound {
                    (false, String::new(), "Dagger CLI not found".to_string())
                } else {
                    (false, String::new(), format!("Failed to execute dagger: {}", e))
                }
            }
        }
    }

    fn run_go(args: Option<&str>) -> (bool, String, String) {
        let mut cmd = Command::new("go");
        cmd.arg("run").arg("main.go");
        
        if let Some(a) = args {
            for arg in a.split_whitespace() {
                cmd.arg(arg);
            }
        }
        
        match cmd.output() {
            Ok(output) => (
                output.status.success(),
                String::from_utf8_lossy(&output.stdout).to_string(),
                String::from_utf8_lossy(&output.stderr).to_string(),
            ),
            Err(e) => (false, String::new(), format!("Failed to run go: {}", e)),
        }
    }

    fn parse_args_from_json(json: serde_json::Value) -> Vec<String> {
        let mut args = Vec::new();
        
        match json {
            serde_json::Value::Object(map) => {
                for (key, value) in map {
                    args.push(format!("--{}", key));
                    match value {
                        serde_json::Value::String(s) => args.push(s),
                        serde_json::Value::Number(n) => args.push(n.to_string()),
                        serde_json::Value::Bool(true) => { args.pop(); }
                        serde_json::Value::Bool(false) => { args.pop(); }
                        serde_json::Value::Array(arr) => {
                            for item in arr {
                                args.push(item.to_string().trim_matches('"').to_string());
                            }
                        }
                        _ => args.push(value.to_string()),
                    }
                }
            }
            serde_json::Value::Array(arr) => {
                for item in arr {
                    args.push(item.to_string().trim_matches('"').to_string());
                }
            }
            _ => {
                args.push(json.to_string().trim_matches('"').to_string());
            }
        }
        
        args
    }
}

#[tool_router]
impl DaggerServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Get the installed Dagger version")]
    fn dagger_version(&self) -> String {
        let (success, stdout, stderr) = Self::run_dagger(&["version"]);
        if success {
            format!("Dagger version:\n{}", stdout.trim())
        } else {
            format!("Failed to get Dagger version: {}", stderr)
        }
    }

    #[tool(description = "Run a Dagger function from a module")]
    fn dagger_call(
        &self,
        Parameters(ModuleFunctionArgs { module, function, args }): Parameters<ModuleFunctionArgs>,
    ) -> String {
        let mut cmd_args: Vec<String> = vec!["-m".to_string(), module, "call".to_string(), function];
        
        if let Some(args_json) = args {
            match serde_json::from_str::<serde_json::Value>(&args_json) {
                Ok(json_args) => {
                    let owned_args = Self::parse_args_from_json(json_args);
                    cmd_args.extend(owned_args);
                }
                Err(e) => {
                    return format!("Invalid JSON args: {}", e);
                }
            }
        }
        
        let refs: Vec<&str> = cmd_args.iter().map(|s| s.as_str()).collect();
        let (success, stdout, stderr) = Self::run_dagger(&refs);

        if success {
            stdout
        } else {
            format!("Dagger call failed: {}", stderr)
        }
    }

    #[tool(description = "List all functions available in a Dagger module")]
    fn dagger_functions(
        &self,
        Parameters(ModuleFunctionArgs { module, .. }): Parameters<ModuleFunctionArgs>,
    ) -> String {
        let (success, stdout, stderr) = Self::run_dagger(&["-m", &module, "functions"]);
        if success {
            format!("Available functions in {}:\n{}", module, stdout.trim())
        } else {
            format!("Failed to list functions: {}", stderr)
        }
    }

    #[tool(description = "Build a container image using Dagger")]
    fn dagger_build(
        &self,
        Parameters(BuildArgs { module, function, push_target }): Parameters<BuildArgs>,
    ) -> String {
        let mut cmd_args: Vec<String> = vec!["-m".to_string(), module, "call".to_string(), function];
        
        if let Some(target) = push_target {
            cmd_args.push(format!("--export-to={}", target));
        }
        
        let refs: Vec<&str> = cmd_args.iter().map(|s| s.as_str()).collect();
        let (success, stdout, stderr) = Self::run_dagger(&refs);

        if success {
            format!("Build completed successfully:\n{}", stdout)
        } else {
            format!("Build failed: {}", stderr)
        }
    }

    #[tool(description = "Execute a Dagger query (GraphQL)")]
    fn dagger_query(
        &self,
        Parameters(QueryArgs { query }): Parameters<QueryArgs>,
    ) -> String {
        let (success, stdout, stderr) = Self::run_dagger(&["query", "-q", &query]);
        if success {
            stdout
        } else {
            format!("Query failed: {}", stderr)
        }
    }

    #[tool(description = "Run dagger shell with a command")]
    fn dagger_shell(
        &self,
        Parameters(ShellArgs { command }): Parameters<ShellArgs>,
    ) -> String {
        let (success, stdout, stderr) = Self::run_dagger(&["shell", "-c", &command]);
        if success {
            stdout
        } else {
            format!("Shell command failed: {}", stderr)
        }
    }

    #[tool(description = "Initialize a new Dagger module in the current directory")]
    fn dagger_init(
        &self,
        Parameters(InitArgs { name }): Parameters<InitArgs>,
    ) -> String {
        let (success, stdout, stderr) = Self::run_dagger(&["init", "--name", &name]);
        if success {
            format!("Initialized Dagger module '{}':\n{}", name, stdout)
        } else {
            format!("Init failed: {}", stderr)
        }
    }

    #[tool(description = "Run Dagger with a Go module (for dagger.go files)")]
    fn dagger_go(
        &self,
        Parameters(GoArgs { args }): Parameters<GoArgs>,
    ) -> String {
        let (success, stdout, stderr) = Self::run_go(args.as_deref());
        if success {
            stdout
        } else {
            format!("Go run failed: {}", stderr)
        }
    }
}

#[tool_handler]
impl ServerHandler for DaggerServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(
                "Dagger MCP Server - Run Dagger CI/CD pipelines, build containers, and manage Dagger modules. \
                 Use dagger_version to check installation, dagger_functions to discover available functions, \
                 and dagger_call to execute Dagger functions."
            )
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("dagger_mcp_server=info".parse()?))
        .init();

    tracing::info!("Starting Dagger MCP Server...");

    let server = DaggerServer::new();
    server.serve(stdio()).await?;

    Ok(())
}
