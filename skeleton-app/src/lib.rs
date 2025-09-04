// HYPERWARE SKELETON APP
// This is a minimal, well-commented skeleton app for the Hyperware platform
// using the Hyperapp framework (macro-driven approach).

// CRITICAL IMPORTS - DO NOT MODIFY THESE
// The hyperprocess_macro provides everything you need including:
// - Async/await support (custom runtime)
// - Automatic WIT (WebAssembly Interface Types) generation
// - State persistence
// - HTTP/WebSocket bindings
use hyperprocess_macro::*;

// HYPERWARE PROCESS LIB IMPORTS
// These are provided by the hyperprocess_macro, DO NOT add hyperware_process_lib to Cargo.toml
use hyperware_process_lib::{
    our,                    // Gets current node/process identity
    homepage::add_to_homepage,  // Adds app icon to Hyperware homepage
    hypermap::{Hypermap, HYPERMAP_FIRST_BLOCK, contract},
    eth::{Filter, BlockNumberOrTag, EthSubResult, Log, SubscriptionResult},
    print_to_terminal,
    hyperapp::SaveOptions,
    kiprintln,
};

// Import SolEvent trait for SIGNATURE and decode_log_data methods
use alloy_sol_types::SolEvent;


// Standard imports for serialization
use serde::{Deserialize, Serialize};

// STEP 1: DEFINE YOUR APP STATE
// This struct holds all persistent data for your app
// It MUST derive Default, Serialize, and Deserialize
// Add PartialEq if you use this type in WIT interfaces
#[derive(Default, Serialize, Deserialize)]
pub struct AppState {
    // Example fields - replace with your app's data
    counter: u32,
    messages: Vec<String>,
    // Hypermap for ETH log processing
    hypermap: Option<Hypermap>,
}

// STEP 2: IMPLEMENT YOUR APP LOGIC
// The #[hyperprocess] attribute goes HERE, before the impl block
#[hyperprocess(
    // App name shown in the UI and logs
    name = "Skeleton App",
    
    // Enable UI serving at root path
    ui = Some(HttpBindingConfig::default()),
    
    // HTTP API endpoints - MUST include /api for frontend communication
    endpoints = vec![
        Binding::Http { 
            path: "/api", 
            config: HttpBindingConfig::new(false, false, false, None) 
        }
    ],
    
    // State persistence options:
    // - EveryMessage: Save after each message (safest, slower)
    // - OnInterval(n): Save every n seconds
    // - Never: No automatic saves (manual only)
    save_config = SaveOptions::EveryMessage,
    
    // WIT world name - must match package naming convention
    wit_world = "skeleton-app-dot-os-v0"
)]
impl AppState {
    // INITIALIZATION FUNCTION
    // Runs once when your process starts
    // Use this to:
    // - Register with the homepage
    // - Set up initial state
    // - Connect to other system processes
    #[init]
    async fn initialize(&mut self) {
        // Add your app to the Hyperware homepage
        // Parameters: name, icon (emoji), path, widget
        add_to_homepage("Skeleton App", Some("🦴"), Some("/"), None);
        
        // Initialize your app state
        self.counter = 0;
        self.messages.push("App initialized!".to_string());
        
        // Initialize hypermap and start ETH subscription
        let hypermap = Hypermap::default(60);
                
        let _ = hypermap
        .provider
        .subscribe(23, make_filter(&hypermap, None));
        
        kiprintln!("🎯 Started ETH subscription loop for new events");
        self.hypermap = Some(hypermap);
 
    }
    
    // HTTP ENDPOINT EXAMPLE
    // CRITICAL: ALL HTTP endpoints MUST accept _request_body parameter
    // even if they don't use it. This is a framework requirement.
    #[http]
    async fn get_status(&self, _request_body: String) -> String {
        // Return current app status as JSON
        serde_json::json!({
            "counter": self.counter,
            "message_count": self.messages.len(),
            "node": our().node
        }).to_string()
    }
    
    // HTTP ENDPOINT WITH PARAMETERS
    // Frontend sends parameters as either:
    // - Single value: { "MethodName": value }
    // - Multiple values as tuple: { "MethodName": [val1, val2] }
    #[http]
    async fn increment_counter(&mut self, request_body: String) -> Result<u32, String> {
        // Parse the increment amount from request
        let amount: u32 = match serde_json::from_str(&request_body) {
            Ok(val) => val,
            Err(_) => 1, // Default increment
        };
        
        self.counter += amount;
        self.messages.push(format!("Counter incremented by {}", amount));
        
        Ok(self.counter)
    }
    
    // HTTP ENDPOINT RETURNING COMPLEX DATA
    // For complex types, return as JSON string to avoid WIT limitations
    #[http]
    async fn get_messages(&self, _request_body: String) -> String {
        serde_json::to_string(&self.messages).unwrap_or_else(|_| "[]".to_string())
    }
    
    // TEST ENDPOINT: Manually fetch logs to force ETH handler testing
    #[http]
    async fn test_fetch_logs(&mut self, _request_body: String) -> String {
        kiprintln!("🧪 Manual log fetch test started...");
        
        if let Some(ref hypermap) = self.hypermap {
            let filter = make_filter(hypermap, None);
            kiprintln!("📋 Filter created for manual fetch, fetching logs...");
            
            match hypermap.provider.get_logs(&filter) {
                Ok(logs) => {
                    let count = logs.len();
                    kiprintln!("📥 Found {} logs from manual fetch", count);
                    
                    if count > 0 {
                        // Process logs manually to simulate ETH handler
                        for (i, log) in logs.iter().take(5).enumerate() {
                            kiprintln!("🔍 Manual processing log {}: block={:?}", i+1, log.block_number);
                            self.process_hypermap_log(log).await;
                        }
                        let result = format!("✅ Found and processed {} logs (showing first 5)", count);
                        self.messages.push(result.clone());
                        result
                    } else {
                        let result = "❌ No logs found in the last month - hypermap might be quiet".to_string();
                        self.messages.push(result.clone());
                        result
                    }
                }
                Err(e) => {
                    let error_msg = format!("❌ Error fetching logs: {:?}", e);
                    kiprintln!("{}", error_msg);
                    self.messages.push(error_msg.clone());
                    error_msg
                }
            }
        } else {
            "❌ Hypermap not initialized".to_string()
        }
    }
    
    // FORCE ETH HANDLER TEST: Simulate receiving an ETH event
    #[http]
    async fn test_eth_handler(&mut self, _request_body: String) -> String {
        kiprintln!("🧪 Testing ETH handler directly...");
        
        // This will trigger the ETH handler flow and help debug it
        self.messages.push("Testing ETH handler manually".to_string());
        kiprintln!("🔔 Simulating ETH handler call...");
        
        // Check if we have hypermap and can get current block
        if let Some(ref hypermap) = self.hypermap {
            match hypermap.provider.get_block_number() {
                Ok(current_block) => {
                    let msg = format!("📊 Current block: {}, ETH handler ready!", current_block);
                    kiprintln!("{}", msg);
                    self.messages.push(msg.clone());
                    msg
                }
                Err(e) => {
                    let error = format!("❌ ETH provider error: {:?}", e);
                    kiprintln!("{}", error);
                    self.messages.push(error.clone());
                    error
                }
            }
        } else {
            "❌ Hypermap not initialized".to_string()
        }
    }
    
    // ETH HANDLER for processing hypermap logs
    // This handles subscription updates from eth:distro:sys
    #[eth]
    async fn handle_eth(&mut self, eth_sub_result: EthSubResult) -> String {
        kiprintln!("🔔 ETH handler called! Processing subscription result...");
        match eth_sub_result {
            Ok(eth_sub) => {
                let msg = format!("Got ETH subscription update: id={}", eth_sub.id);
                self.messages.push(msg.clone());
                kiprintln!("✅ {}", msg);
                
                // Debug: Print the raw result
                kiprintln!("📊 Raw ETH result: {:?}", eth_sub.result);
                
                // Try to decode the result as a Log
                if let Ok(log_result) = serde_json::from_value::<SubscriptionResult>(eth_sub.result) {
                    match log_result {
                        SubscriptionResult::Log(log) => {
                            self.process_hypermap_log(&log).await;
                            kiprintln!("Log processed successfully");
                            "Log processed successfully".to_string()
                            
                        },
                        _ => {
                            self.messages.push("Non-log subscription result received".to_string());
                            kiprintln!("Non-log result");
                            "Non-log result".to_string()
                        }
                    }
                } else {
                    self.messages.push("Failed to parse subscription result".to_string());
                    kiprintln!("Parse error");
                    "Parse error".to_string()
                }
            }
            Err(eth_sub_error) => {
                let error_msg = format!("ETH subscription error: id={}, error={}", 
                    eth_sub_error.id, eth_sub_error.error);
                self.messages.push(error_msg.clone());
                kiprintln!("{}", error_msg);
                
                // Attempt to resubscribe on error
                if let Some(ref hypermap) = self.hypermap {
                    kiprintln!("🔄 Attempting to resubscribe after error...");
                    let new_filter = make_filter(hypermap, None);
                    let _ =hypermap.provider.subscribe(23, new_filter);
                    kiprintln!("✅ Resubscribed with new filter");
                    self.messages.push("Resubscribed after error".to_string());
                } else {
                    kiprintln!("❌ Cannot resubscribe - hypermap not available");
                }
                
                "Subscription error handled and resubscribed".to_string()
            }
        }
    }
    
}

fn make_filter(hypermap: &Hypermap, from_block: Option<u64>) -> Filter {
    print_to_terminal(
        2,
        &format!("hypermap.address {}", &hypermap.address().to_string()),
    );
    
    // Get current block and use a very conservative approach
    let safe_from_block = if let Some(fb) = from_block {
        kiprintln!("🎯 Using provided from_block: {}", fb);
        fb
    } else if let Ok(latest_block) = hypermap.provider.get_block_number() {
        // Use last 50,000 blocks (about 1 day on Base)
        let recent_blocks = 50_000u64;
        let safe_block = latest_block.saturating_sub(recent_blocks).max(HYPERMAP_FIRST_BLOCK);
        kiprintln!("📊 Using last 50,000 blocks: {} to {} (hypermap_first: {})", 
            safe_block, latest_block, HYPERMAP_FIRST_BLOCK);
        safe_block
    } else {
        // Very conservative fallback - just use hypermap first block
        kiprintln!("⚠️ Using HYPERMAP_FIRST_BLOCK fallback: {}", HYPERMAP_FIRST_BLOCK);
        HYPERMAP_FIRST_BLOCK
    };
    
    kiprintln!("🔧 Creating filter: from_block={}, to_block=Latest", safe_from_block);
    
    Filter::new()
        .address(*hypermap.address())
        .from_block(safe_from_block)
        .to_block(BlockNumberOrTag::Latest)
        .events(vec![
            contract::Mint::SIGNATURE_HASH,
            contract::Note::SIGNATURE_HASH,
            contract::Fact::SIGNATURE_HASH,
        ])
}

impl AppState {
    // Helper method to process hypermap logs
    async fn process_hypermap_log(&mut self, log: &Log) {
        self.messages.push(format!("Processing log from block: {:?}", log.block_number));
        
        // Check which event this log represents
        if let Some(topic) = log.topics().get(0) {
            match *topic {
                contract::Mint::SIGNATURE_HASH => {
                    if let Ok(decoded) = contract::Mint::decode_log_data(&log.data(), true) {
                        let label = String::from_utf8_lossy(&decoded.label);
                        let msg = format!("Mint event: parent={}, child={}, label='{}'", 
                            decoded.parenthash, decoded.childhash, label);
                        self.messages.push(msg);
                        kiprintln!("🌱 {}", self.messages.last().unwrap());
                    }
                },
                contract::Note::SIGNATURE_HASH => {
                    if let Ok(decoded) = contract::Note::decode_log_data(&log.data(), true) {
                        let label = String::from_utf8_lossy(&decoded.label);
                        let msg = format!("Note event: parent={}, label='{}', data_len={}", 
                            decoded.parenthash, label, decoded.data.len());
                        self.messages.push(msg);
                        kiprintln!("📝 {}", self.messages.last().unwrap());
                    }
                },
                contract::Fact::SIGNATURE_HASH => {
                    if let Ok(decoded) = contract::Fact::decode_log_data(&log.data(), true) {
                        let label = String::from_utf8_lossy(&decoded.label);
                        let msg = format!("Fact event: parent={}, label='{}', data_len={}", 
                            decoded.parenthash, label, decoded.data.len());
                        self.messages.push(msg);
                        kiprintln!("💡 {}", self.messages.last().unwrap());
                    }
                },
                _ => {
                    self.messages.push(format!("Unknown event signature: {}", topic));
                }
            }
        }
        
        self.counter += 1; // Count processed logs
    }
}


// WIT TYPE COMPATIBILITY NOTES:
// The hyperprocess macro generates WebAssembly Interface Types from your code.
// Supported types:
// ✅ Primitives: bool, u8-u64, i8-i64, f32, f64, String
// ✅ Vec<T> where T is supported
// ✅ Option<T> where T is supported  
// ✅ Simple structs with public fields
// ❌ HashMap - use Vec<(K,V)> instead
// ❌ Fixed arrays [T; N] - use Vec<T>
// ❌ Complex enums with data
// 
// Workaround: Return complex data as JSON strings

// COMMON PATTERNS:

// 1. STATE MANAGEMENT
// Your AppState is automatically persisted based on save_config
// Access current state with &self (read) or &mut self (write)

// 2. ERROR HANDLING
// Return Result<T, String> for fallible operations
// The String error will be sent to the frontend

// 3. FRONTEND COMMUNICATION
// Frontend calls HTTP endpoints via POST to /api
// Body format: { "MethodName": parameters }

// 4. P2P PATTERNS
// - See the P2P patterns guide for implementing P2P features
// - Use #[remote] for methods other nodes can call
// - Use Request API for calling other nodes
// - Always set timeouts for remote calls

// 5. SYSTEM INTEGRATION
// Common system processes you might interact with:
// - "vfs:distro:sys" - Virtual file system
// - "http-server:distro:sys" - HTTP server (automatic with macro)
// - "timer:distro:sys" - Timers and scheduling
// - "kv:distro:sys" - Key-value storage

// DEVELOPMENT WORKFLOW:
// 1. Define your AppState structure
// 2. Add HTTP endpoints for UI interaction
// 3. Add remote endpoints for P2P features
// 4. Build with: kit b --hyperapp
// 5. Start with: kit s
// 6. Access at: http://localhost:8080

// DEBUGGING TIPS:
// - Use println! for backend logs (appears in terminal)
// - Check browser console for frontend errors
// - Common issues:
//   * Missing _request_body parameter
//   * Wrong parameter format (object vs tuple)
//   * ProcessId parsing errors
//   * Missing /our.js in HTML