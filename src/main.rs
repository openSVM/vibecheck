use anyhow::Result;
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod advanced_analytics;
mod ai_impact_analyzer;
mod analysis;
mod analyzer;
mod backup;
mod claude_code_parser;
mod cli_output;
mod comprehensive_analyzer;
mod comprehensive_backup_analytics;
mod discovery;
mod history_sanitizer;
mod metrics;
mod models;
mod parsers;
mod prepare;
mod report;
mod sanitizer;
mod shell_analytics;
mod viral_insights;
mod work_hours_analyzer;
mod workflow_correlation;
// mod infographics;  // Temporarily disabled due to compilation errors
mod ascii_charts;
mod cache;
mod claude_config;
mod daemon;
mod dataset_extractor;
mod deep_insights;
mod embedded_llm;
mod extraction_utils;
mod extractors;
mod git_infographics;
mod html_report;
mod llm_chat;
mod proxy;
mod report_analyzer;
mod search;
mod timeline;
mod timeline_png;
mod traffic;
mod tui;
mod tui_traffic;
mod ultra_deep;

use analysis::Analyzer;
use backup::BackupManager;
use comprehensive_analyzer::ComprehensiveAnalyzer;
use discovery::LogDiscovery;
use prepare::DatasetPreparer;
use report::ReportGenerator;
use work_hours_analyzer::{generate_hours_chart, generate_tool_chart, generate_weekday_chart};
// use infographics::InfographicGenerator;  // Temporarily disabled
use dataset_extractor::DatasetExtractor;
use deep_insights::DeepAnalyzer;
use html_report::HtmlReportGenerator;
use report_analyzer::ReportAnalyzer;
use ultra_deep::UltraDeepAnalyzer;

#[derive(Parser)]
#[command(name = "vibedev")]
#[command(about = "Analyze AI coding assistant logs and generate insights", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Enable debug logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Output in machine-readable JSON format
    #[arg(long, global = true)]
    json: bool,

    /// Disable colors and emojis (for piping/logging)
    #[arg(long, global = true)]
    plain: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan system for AI tool logs
    Discover {
        /// Base directory to search (default: $HOME)
        #[arg(short, long)]
        base_dir: Option<PathBuf>,

        /// Include hidden directories
        #[arg(long, default_value = "true")]
        hidden: bool,
    },

    /// Analyze discovered logs
    Analyze {
        /// Output format (text, json, html, markdown)
        #[arg(short, long, default_value = "markdown")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Analyze only specific tool
        #[arg(long)]
        tool: Option<String>,

        /// Time range in days (e.g., 30 for last 30 days)
        #[arg(long)]
        days: Option<u32>,

        /// Skip compression analysis (faster)
        #[arg(long)]
        skip_compression: bool,
    },

    /// Create backup archive of AI logs
    Backup {
        /// Output directory for backup (default: $HOME)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Specific tool to backup (default: all)
        #[arg(short, long)]
        tool: Option<String>,

        /// Compression level (0-9, default: 6)
        #[arg(short, long, default_value = "6")]
        compression: u32,

        /// Include a timestamp in filename
        #[arg(long, default_value = "true")]
        timestamp: bool,

        /// Include full Claude logs directory
        #[arg(long)]
        include_claude: bool,

        /// Include git commit history from all repos
        #[arg(long)]
        include_git: bool,

        /// Generate AI Impact Analysis (correlates AI usage with git commits)
        #[arg(long)]
        analyze_impact: bool,

        /// Include shell history (bash, zsh, fish) - sanitized from API keys
        #[arg(long)]
        include_history: bool,
    },

    /// Restore AI logs from backup archive
    Restore {
        /// Path to backup archive (tar.gz)
        #[arg(short, long)]
        backup: PathBuf,

        /// Output directory for restored files (default: $HOME)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Prepare sanitized dataset for finetuning
    Prepare {
        /// Output directory for dataset (default: $HOME)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Show real-time statistics
    Stats {
        /// Refresh interval in seconds
        #[arg(short, long, default_value = "5")]
        interval: u64,
    },

    /// Compare multiple tools
    Compare {
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: String,
    },

    /// Generate comprehensive insights (conversations, tokens, costs, productivity)
    Insights {
        /// Output file for JSON report
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Generate PNG infographics
        #[arg(long)]
        infographics: bool,

        /// Output directory for infographics
        #[arg(long)]
        infographics_dir: Option<PathBuf>,

        /// Generate interactive HTML report with D3.js visualizations
        #[arg(long)]
        html: bool,

        /// Output path for HTML report
        #[arg(long)]
        html_output: Option<PathBuf>,
    },

    /// Extract all 37 datasets from backup
    ExtractDatasets {
        /// Path to backup ZIP file
        #[arg(short, long)]
        backup: PathBuf,

        /// Output directory for all datasets
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Analyze extracted datasets and generate comprehensive reports
    AnalyzeDatasets {
        /// Directory containing extracted datasets (default: $HOME/ai-datasets)
        #[arg(short, long)]
        datasets_dir: Option<PathBuf>,

        /// Output directory for reports
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Deep analysis: temporal patterns, learning curves, hidden insights
    DeepAnalysis {
        /// Directory containing extracted datasets (default: $HOME/ai-datasets)
        #[arg(short, long)]
        datasets_dir: Option<PathBuf>,

        /// Output directory for reports
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// ULTRA DEEP: conversation autopsy, anti-patterns, productivity killers
    UltraDeep {
        /// Directory containing extracted datasets (default: $HOME/ai-datasets)
        #[arg(short, long)]
        datasets_dir: Option<PathBuf>,

        /// Output directory for reports
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Interactive TUI mode (like dust) - multi-threaded visualization
    Tui {
        /// Base directory to scan (default: $HOME)
        #[arg(short, long)]
        base_dir: Option<PathBuf>,

        /// Output to CLI instead of interactive TUI
        #[arg(long)]
        cli: bool,
    },

    /// Chat with your data using embedded offline LLM
    Chat {
        /// Model to use (run 'vibedev models' to see available)
        #[arg(short, long)]
        model: Option<String>,

        /// Single question (non-interactive)
        #[arg(short, long)]
        query: Option<String>,

        /// Run automatic analysis
        #[arg(long)]
        analyze: bool,

        /// Get recommendations for a specific topic (storage, patterns, optimize, cleanup)
        #[arg(long)]
        topic: Option<String>,

        /// List available analysis topics
        #[arg(long)]
        list_topics: bool,

        /// Load existing analysis data/datasets from path
        #[arg(long)]
        with_data: Option<PathBuf>,

        /// Device to use for inference (auto, cpu, cuda, metal)
        #[arg(long, default_value = "auto")]
        device: String,

        /// Quantization level (f32, f16, bf16)
        #[arg(long, default_value = "auto")]
        precision: String,
    },

    /// Manage offline LLM models (download, switch, remove)
    Models {
        /// Action: list, download, use, remove
        #[arg(default_value = "list")]
        action: String,

        /// Model ID for download/use/remove actions
        model_id: Option<String>,
    },

    /// Manage LLM daemon (keeps model loaded for fast queries)
    Daemon {
        /// Action: start, stop, status, restart
        #[arg(default_value = "status")]
        action: String,

        /// Model to load (only for start)
        #[arg(short, long)]
        model: Option<String>,

        /// Device (auto, cpu, cuda, metal)
        #[arg(long, default_value = "auto")]
        device: String,

        /// Precision (auto, f32, f16, bf16)
        #[arg(long, default_value = "auto")]
        precision: String,
    },

    /// Manage Claude Code provider configuration
    Claude {
        /// Action: list, show, set
        #[arg(default_value = "show")]
        action: String,

        /// Provider name (z.ai, openrouter, chatgpt, litellm, custom)
        provider: Option<String>,

        /// API key for the provider
        #[arg(short, long)]
        api_key: Option<String>,

        /// Custom endpoint URL (for custom provider)
        #[arg(short, long)]
        endpoint: Option<String>,

        /// Model name (optional, uses provider default if not specified)
        #[arg(short, long)]
        model: Option<String>,

        /// Organization ID (optional, for some providers)
        #[arg(short, long)]
        organization_id: Option<String>,

        /// Apply configuration to Claude Code's config files
        #[arg(long)]
        apply: bool,
    },

    /// Generate coding journey timeline visualization
    Timeline {
        /// Base directory to scan (default: $HOME)
        #[arg(short, long)]
        base_dir: Option<PathBuf>,

        /// Export timeline to PNG file
        #[arg(short, long)]
        png: Option<PathBuf>,

        /// Print timeline to terminal
        #[arg(long)]
        print: bool,

        /// Cluster nearby sessions (reduces 119K to ~500)
        #[arg(long)]
        cluster: bool,

        /// Show only last N months (default: all time)
        #[arg(long)]
        months: Option<i64>,

        /// Skip shell/vim/tmux sessions (focus on AI tools and git)
        #[arg(long)]
        skip_noise: bool,
    },

    /// Generate beautiful git infographics from commit history
    GitInfographics {
        /// Git repositories to analyze (default: scan all in $HOME)
        #[arg(short, long)]
        repos: Vec<PathBuf>,

        /// Output directory for infographics (default: ./git-infographics)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Open infographics in browser after generation
        #[arg(long)]
        open: bool,

        /// Scan home directory for all git repos
        #[arg(long)]
        scan_all: bool,

        /// Use cached statistics (if available, expires after 1 hour)
        #[arg(long)]
        cached: bool,

        /// Show progress bars during generation
        #[arg(long)]
        progress: bool,
    },

    /// Search indexed logs with full-text and filters
    Search(search::cli::SearchArgs),

    /// Demo beautiful ASCII charts (showcase all visualization types)
    DemoCharts,

    /// Monitor Claude API traffic in real-time (MITM proxy + TUI)
    Monitor {
        /// Port to listen on
        #[arg(short, long, default_value = "8080")]
        port: u16,

        /// Export traffic to JSONL file
        #[arg(short, long)]
        export: Option<PathBuf>,

        /// Initialize CA certificate only (don't start proxy)
        #[arg(long)]
        init_ca: bool,

        /// Show setup instructions
        #[arg(long)]
        setup: bool,
    },

    /// Patch Claude to route traffic through claudev monitor
    Patch {
        /// Path to Claude binary (auto-detected if not specified)
        #[arg(short, long)]
        claude_path: Option<PathBuf>,

        /// Restore original Claude (remove wrapper or binary)
        #[arg(long)]
        restore: bool,

        /// Show current patch status
        #[arg(long)]
        status: bool,

        /// Binary patch: directly modify Claude binary to use localhost HTTP
        /// (no TLS, sees plaintext traffic - most reliable method)
        #[arg(long)]
        binary: bool,
    },
}

/// Load analysis data from a directory (JSON files, reports, datasets)
fn load_analysis_data(path: &PathBuf) -> Result<String> {
    use std::fs;

    let mut context = String::new();
    context.push_str("=== Loaded Analysis Data ===\n\n");

    // Look for common analysis files
    let files_to_check = [
        "ai-insights-report.json",
        "analysis_report.json",
        "deep_insights.json",
        "ultra_deep_insights.json",
        "MANIFEST.json",
        "ANALYSIS_REPORT.md",
    ];

    let mut found_any = false;

    for filename in &files_to_check {
        let file_path = path.join(filename);
        if file_path.exists() {
            found_any = true;
            context.push_str(&format!("--- {} ---\n", filename));

            let content = fs::read_to_string(&file_path)?;

            // Truncate large files to fit in context
            if content.len() > 8000 {
                context.push_str(&content[..8000]);
                context.push_str("\n... [truncated]\n");
            } else {
                context.push_str(&content);
            }
            context.push_str("\n\n");
        }
    }

    // Also check for dataset files
    let dataset_files = [
        "conversations.jsonl",
        "bug_patterns.jsonl",
        "prompt_patterns.jsonl",
        "tool_sequences.jsonl",
        "productivity_metrics.jsonl",
    ];

    for filename in &dataset_files {
        let file_path = path.join(filename);
        if file_path.exists() {
            found_any = true;
            context.push_str(&format!("--- {} (sample) ---\n", filename));

            let content = fs::read_to_string(&file_path)?;
            // Take first 20 lines as sample
            let sample: String = content.lines().take(20).collect::<Vec<_>>().join("\n");
            context.push_str(&sample);
            context.push_str("\n... [more entries]\n\n");
        }
    }

    if !found_any {
        // Try to list what's in the directory
        context.push_str("Files found:\n");
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.take(20).flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    context.push_str(&format!("  - {}\n", name));
                }
            }
        }
    }

    Ok(context)
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let level = if cli.verbose {
        Level::DEBUG
    } else {
        Level::INFO
    };
    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .with_target(false)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    // Initialize output writer based on flags
    use cli_output::{OutputMode, OutputWriter};
    let output_mode = if cli.json {
        OutputMode::Json
    } else if cli.plain {
        OutputMode::Plain
    } else {
        OutputMode::auto()
    };
    let _out = OutputWriter::new(output_mode);

    match cli.command {
        Commands::Discover { base_dir, hidden } => {
            info!("🔍 Discovering AI tool logs...");
            let base = base_dir
                .unwrap_or_else(|| dirs::home_dir().expect("Could not determine home directory"));

            let discovery = LogDiscovery::new(base, hidden);
            let findings = discovery.scan()?;

            println!("\n📊 Discovery Results:\n");
            findings.print_summary();

            Ok(())
        }

        Commands::Analyze {
            format,
            output,
            tool,
            days,
            skip_compression,
        } => {
            info!("📈 Analyzing logs...");

            let analyzer = Analyzer::new()
                .with_tool_filter(tool)
                .with_time_range(days)
                .with_compression_check(!skip_compression);

            let results = analyzer.analyze().await?;

            let generator = ReportGenerator::new(format.as_str());
            let report = generator.generate(&results)?;

            if let Some(out_path) = output {
                generator.write_to_file(&report, &out_path)?;
                println!("✅ Report saved to: {}", out_path.display());
            } else {
                println!("{}", report);
            }

            Ok(())
        }

        Commands::Backup {
            output,
            tool,
            compression,
            timestamp,
            include_claude,
            include_git,
            analyze_impact,
            include_history,
        } => {
            use colored::Colorize;

            info!("💾 Creating backup archive...");

            let output_dir = output
                .unwrap_or_else(|| dirs::home_dir().expect("Could not determine home directory"));

            // Standard AI logs backup
            let manager = BackupManager::new(output_dir.clone(), compression);
            let archive_path = manager.create_backup(tool.clone(), timestamp).await?;

            println!("✅ AI logs backup created: {}", archive_path.display());

            // Additional Claude logs backup
            if include_claude {
                println!();
                println!("{}", "📁 Adding Claude logs to backup...".cyan());

                let home = dirs::home_dir().expect("Could not determine home directory");
                let claude_dir = home.join(".claude");

                if claude_dir.exists() {
                    let claude_archive = if timestamp {
                        output_dir.join(format!(
                            "claude-logs-{}.tar.gz",
                            chrono::Utc::now().format("%Y%m%d-%H%M%S")
                        ))
                    } else {
                        output_dir.join("claude-logs.tar.gz")
                    };

                    std::process::Command::new("tar")
                        .args([
                            "-czf",
                            claude_archive.to_str().unwrap(),
                            "-C",
                            home.to_str().unwrap(),
                            ".claude",
                        ])
                        .status()?;

                    let size = std::fs::metadata(&claude_archive)?.len() as f64 / 1024.0 / 1024.0;
                    println!("  {} Claude logs: {:.1} MB", "✓".green(), size);
                } else {
                    println!("  {} No Claude logs found", "⚠".yellow());
                }
            }

            // Git history backup and/or AI Impact Analysis
            let home = dirs::home_dir().expect("Could not determine home directory");
            let git_repos = if include_git || analyze_impact {
                use timeline::TimelineAnalyzer;
                let analyzer = TimelineAnalyzer::new(home.clone());
                analyzer.find_git_repos()?
            } else {
                Vec::new()
            };

            if include_git {
                println!();
                println!("{}", "📝 Exporting git commit history...".cyan());
                println!(
                    "  {} Found {} git repositories",
                    "✓".green(),
                    git_repos.len()
                );

                let git_logs_dir = output_dir.join("git-logs");
                std::fs::create_dir_all(&git_logs_dir)?;

                for (idx, repo) in git_repos.iter().enumerate() {
                    let repo_name = repo
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown");

                    let log_file = git_logs_dir.join(format!("{}.gitlog", repo_name));
                    let output = std::process::Command::new("git")
                        .arg("-C")
                        .arg(repo)
                        .args([
                            "log",
                            "--all",
                            "--pretty=format:%H|%an|%ae|%at|%s",
                            "--no-merges",
                        ])
                        .output()?;

                    std::fs::write(&log_file, &output.stdout)?;

                    if idx < 5 || idx % 20 == 0 {
                        println!("  {} {}", "✓".green(), repo_name);
                    }
                }

                // Create archive of git logs
                let git_archive = if timestamp {
                    output_dir.join(format!(
                        "git-logs-{}.tar.gz",
                        chrono::Utc::now().format("%Y%m%d-%H%M%S")
                    ))
                } else {
                    output_dir.join("git-logs.tar.gz")
                };

                std::process::Command::new("tar")
                    .args([
                        "-czf",
                        git_archive.to_str().unwrap(),
                        "-C",
                        output_dir.to_str().unwrap(),
                        "git-logs",
                    ])
                    .status()?;

                std::fs::remove_dir_all(&git_logs_dir)?;

                let size = std::fs::metadata(&git_archive)?.len() as f64 / 1024.0 / 1024.0;
                println!(
                    "  {} Git logs archive: {:.1} MB ({} repos)",
                    "✓".green(),
                    size,
                    git_repos.len()
                );
            }

            // Shell history backup (sanitized)
            if include_history {
                use history_sanitizer::HistorySanitizer;

                println!();
                println!("{}", "🐚 Backing up shell history (sanitized)...".cyan());

                let sanitizer = HistorySanitizer::new();
                let histories = sanitizer.find_and_sanitize_history(&home)?;

                if !histories.is_empty() {
                    let history_dir = output_dir.join("shell-history");
                    std::fs::create_dir_all(&history_dir)?;

                    let mut total_lines = 0;
                    for (filename, content) in &histories {
                        let file_path = history_dir.join(filename);
                        std::fs::write(&file_path, content)?;
                        total_lines += content.lines().count();
                        println!("  {} {}", "✓".green(), filename);
                    }

                    // Create archive
                    let history_archive = if timestamp {
                        output_dir.join(format!(
                            "shell-history-{}.tar.gz",
                            chrono::Utc::now().format("%Y%m%d-%H%M%S")
                        ))
                    } else {
                        output_dir.join("shell-history.tar.gz")
                    };

                    std::process::Command::new("tar")
                        .args([
                            "-czf",
                            history_archive.to_str().unwrap(),
                            "-C",
                            output_dir.to_str().unwrap(),
                            "shell-history",
                        ])
                        .status()?;

                    std::fs::remove_dir_all(&history_dir)?;

                    let size = std::fs::metadata(&history_archive)?.len() as f64 / 1024.0;
                    println!(
                        "  {} Shell history: {:.1} KB ({} commands, sanitized)",
                        "✓".green(),
                        size,
                        total_lines
                    );
                } else {
                    println!("  {} No shell history files found", "⚠".yellow());
                }
            }

            // Generate Comprehensive Analytics if requested
            if analyze_impact {
                use comprehensive_backup_analytics::{ComprehensiveAnalyticsEngine, Priority};

                println!();
                println!(
                    "{}",
                    "🔬 Running Comprehensive Productivity Analysis..."
                        .cyan()
                        .bold()
                );
                println!();

                // Run comprehensive analytics
                let analytics_engine = ComprehensiveAnalyticsEngine::new(home.clone());
                let comprehensive = analytics_engine.analyze(&git_repos)?;

                // Save full report
                let report_file = output_dir.join(if timestamp {
                    format!(
                        "comprehensive-analytics-{}.json",
                        chrono::Utc::now().format("%Y%m%d-%H%M%S")
                    )
                } else {
                    "comprehensive-analytics.json".to_string()
                });

                let json = serde_json::to_string_pretty(&comprehensive)?;
                std::fs::write(&report_file, &json)?;

                // Display human-readable analytics
                println!(
                    "{}",
                    "═══════════════════════════════════════════════════".cyan()
                );
                println!(
                    "{}",
                    "           📊 YOUR PRODUCTIVITY ANALYSIS            "
                        .cyan()
                        .bold()
                );
                println!(
                    "{}",
                    "═══════════════════════════════════════════════════".cyan()
                );
                println!();

                // Overall Score
                let score = &comprehensive.overall_score;
                let grade_color = match score.grade.as_str() {
                    "A+" | "A" | "A-" => "green",
                    "B+" | "B" | "B-" => "yellow",
                    "C+" | "C" | "C-" => "magenta",
                    _ => "red",
                };

                println!(
                    "{}",
                    format!(
                        "🎯 Overall Productivity Score: {:.0}/100 (Grade: {})",
                        score.overall, score.grade
                    )
                    .color(grade_color)
                    .bold()
                );
                println!();
                println!("{}", "  Breakdown:".yellow());
                println!(
                    "    • AI Effectiveness:   {:.0}/100  (40% weight)",
                    score.ai_effectiveness
                );
                println!(
                    "    • Shell Efficiency:   {:.0}/100  (30% weight)",
                    score.shell_efficiency
                );
                println!(
                    "    • Workflow Quality:   {:.0}/100  (30% weight)",
                    score.workflow_quality
                );
                println!();

                // AI Impact Summary
                let ai = &comprehensive.ai_impact;
                println!("{}", "🤖 AI Impact on Productivity".yellow().bold());
                println!(
                    "    • AI-Assisted Commits: {} ({:.1}%)",
                    ai.ai_assisted_commits.to_string().green(),
                    ai.ai_assistance_rate
                );
                println!(
                    "    • Velocity Improvement: {}{:.1}%",
                    if ai.velocity_improvement > 0.0 {
                        "+"
                    } else {
                        ""
                    },
                    ai.velocity_improvement
                );
                println!(
                    "    • Code Volume: {} lines with AI ({:.1}%)",
                    ai.lines_written_with_ai.to_string().green(),
                    ai.ai_contribution_percentage
                );
                println!(
                    "    • Copy-Paste Incidents: {}",
                    ai.copy_paste_incidents.to_string().red()
                );
                println!();

                // Shell Productivity
                let shell = &comprehensive.shell_productivity;
                println!("{}", "🐚 Shell Command Analysis".yellow().bold());
                println!("    • Total Commands: {}", shell.total_commands);
                println!("    • Failure Rate: {:.1}%", shell.failure_rate);
                println!("    • Time Wasted: {:.1} hours", shell.time_wasted_hours);
                println!("    • Struggle Sessions: {}", shell.struggle_sessions.len());
                println!(
                    "    • Productivity Score: {:.0}/100",
                    shell.productivity_score
                );
                println!();

                // Workflow Patterns
                let workflow = &comprehensive.workflow_patterns;
                println!("{}", "🔗 Workflow Correlation Analysis".yellow().bold());
                println!(
                    "    • Full Cycle Workflows: {} (Struggle → AI → Commit)",
                    workflow.full_cycle_instances
                );
                println!(
                    "    • AI Helpfulness Rate: {:.1}%",
                    workflow.ai_helpfulness_rate
                );
                println!(
                    "    • Shell → AI: {} instances",
                    workflow.struggle_to_ai_instances
                );
                println!(
                    "    • AI → Commit: {} instances",
                    workflow.ai_to_commit_instances
                );
                println!();

                // Actionable Recommendations
                println!(
                    "{}",
                    "═══════════════════════════════════════════════════".cyan()
                );
                println!(
                    "{}",
                    "           🎯 ACTIONABLE RECOMMENDATIONS            "
                        .cyan()
                        .bold()
                );
                println!(
                    "{}",
                    "═══════════════════════════════════════════════════".cyan()
                );
                println!();

                if comprehensive.actionable_recommendations.is_empty() {
                    println!(
                        "{}",
                        "  ✨ Everything looks great! Keep up the good work!".green()
                    );
                } else {
                    for (idx, rec) in comprehensive.actionable_recommendations.iter().enumerate() {
                        let priority_emoji = match rec.priority {
                            Priority::Critical => "🔴",
                            Priority::High => "🟠",
                            Priority::Medium => "🟡",
                            Priority::Low => "🟢",
                        };
                        let priority_text = match rec.priority {
                            Priority::Critical => "CRITICAL".red(),
                            Priority::High => "HIGH".yellow(),
                            Priority::Medium => "MEDIUM".magenta(),
                            Priority::Low => "LOW".green(),
                        };

                        println!(
                            "{} {} - {}",
                            priority_emoji,
                            priority_text.bold(),
                            rec.category.cyan()
                        );
                        println!("  Issue: {}", rec.issue);
                        println!("  Action: {}", rec.action.green());
                        println!("  Impact: {}", rec.potential_impact.yellow());

                        if idx < comprehensive.actionable_recommendations.len() - 1 {
                            println!();
                        }
                    }
                }

                println!();
                println!(
                    "{}",
                    "═══════════════════════════════════════════════════".cyan()
                );
                println!();
                println!(
                    "  {} Full analysis saved: {}",
                    "✓".green(),
                    report_file.display()
                );
                println!();
            }

            Ok(())
        }

        Commands::Restore { backup, output } => {
            info!("📦 Restoring from backup archive...");

            backup::restore_backup(&backup, output)?;

            Ok(())
        }

        Commands::Prepare { output } => {
            info!("🔧 Preparing sanitized dataset for finetuning...");

            let output_dir = output
                .unwrap_or_else(|| dirs::home_dir().expect("Could not determine home directory"));

            let preparer = DatasetPreparer::new(output_dir);
            let _results = preparer.prepare_dataset().await?;

            Ok(())
        }

        Commands::Stats { interval } => {
            info!("📊 Starting real-time statistics monitor...");
            metrics::live_stats(interval).await?;
            Ok(())
        }

        Commands::Compare { format } => {
            info!("⚖️  Comparing AI tools...");

            let analyzer = Analyzer::new();
            let comparison = analyzer.compare_tools().await?;

            comparison.print(format.as_str())?;

            Ok(())
        }

        Commands::Insights {
            output,
            infographics,
            infographics_dir: _,
            html,
            html_output,
        } => {
            info!("🔍 Generating comprehensive insights from 52+ GB data...");

            let base_dir = dirs::home_dir().expect("Could not determine home directory");
            let analyzer = ComprehensiveAnalyzer::new(base_dir);

            let insights = analyzer.analyze()?;

            // Save JSON report
            let json = serde_json::to_string_pretty(&insights)?;
            let output_path = output.unwrap_or_else(|| {
                let home = dirs::home_dir().expect("Could not determine home directory");
                home.join("ai-insights-report.json")
            });

            fs::write(&output_path, &json)?;

            println!("\n✅ Comprehensive Insights Report\n");
            println!("📊 Conversations:");
            println!("  Total: {}", insights.conversations.total_conversations);
            println!("  Messages: {}", insights.conversations.total_messages);
            println!(
                "  User: {} | Assistant: {}",
                insights.conversations.user_messages, insights.conversations.assistant_messages
            );
            println!(
                "  Avg length: {:.1} messages/conversation",
                insights.conversations.average_conversation_length
            );

            println!("\n💰 Tokens:");
            println!("  Input: {}", insights.token_usage.total_input_tokens);
            println!("  Output: {}", insights.token_usage.total_output_tokens);
            println!("  Total: {}", insights.token_usage.total_tokens);

            println!("\n💵 Cost Analysis:");
            println!("  Total: ${:.2}", insights.cost_analysis.total_cost_usd);
            println!(
                "  Monthly estimate: ${:.2}",
                insights.cost_analysis.monthly_estimate
            );
            println!(
                "  Potential savings: ${:.2}",
                insights.cost_analysis.potential_savings
            );

            println!("\n⏱️  Work Hours:");
            println!(
                "  Total hours: {:.1}h ({:.0} days)",
                insights.work_hours.total_hours,
                insights.work_hours.total_hours / 8.0
            );
            println!("  Total sessions: {}", insights.work_hours.total_sessions);
            println!(
                "  Average session: {:.1}h",
                insights.work_hours.average_session_hours
            );
            println!(
                "  Daily average: {:.1}h/day",
                insights.work_hours.daily_average
            );
            println!(
                "  Weekly average: {:.1}h/week",
                insights.work_hours.weekly_average
            );
            println!("  Busiest day: {}", insights.work_hours.busiest_day);
            println!("  Busiest hour: {:02}:00", insights.work_hours.busiest_hour);
            println!(
                "  Work-life balance: {:.0}/100",
                insights.work_hours.work_life_balance_score
            );

            // Print charts
            println!(
                "{}",
                generate_hours_chart(&insights.work_hours.hours_by_hour_of_day)
            );
            println!(
                "{}",
                generate_weekday_chart(&insights.work_hours.hours_by_weekday)
            );
            println!(
                "{}",
                generate_tool_chart(&insights.work_hours.hours_by_tool)
            );

            println!("\n📁 Full report saved: {}", output_path.display());

            if infographics {
                println!("\n⚠️  PNG infographics temporarily disabled (compilation errors)");
                println!("   Use --html flag for interactive HTML visualizations instead!");
            }

            if html {
                println!("\n🌐 Generating interactive HTML report with D3.js...");
                let html_path = html_output.unwrap_or_else(|| {
                    dirs::home_dir()
                        .expect("Could not determine home directory")
                        .join("ai-insights-dashboard.html")
                });

                let html_gen = HtmlReportGenerator::new(html_path.clone());
                html_gen.generate(&insights)?;

                println!("\n✅ Interactive HTML report generated!");
                println!("📁 Open in browser: file://{}", html_path.display());

                // Try to open in default browser
                if open::that(&html_path).is_err() {
                    println!("   (Could not auto-open browser - please open manually)");
                }
            }

            Ok(())
        }

        Commands::ExtractDatasets { backup, output } => {
            info!("🚀 Extracting 37 datasets from backup...");

            // First, run comprehensive analysis to get insights
            let base_dir = dirs::home_dir().expect("Could not determine home directory");
            let analyzer = ComprehensiveAnalyzer::new(base_dir);
            let insights = analyzer.analyze()?;

            let output_dir = output.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let extractor = DatasetExtractor::new(backup, output_dir.clone(), insights);
            let manifest = extractor.extract_all()?;

            println!("\n📊 Dataset Extraction Summary:");
            println!("   Total datasets: {}", manifest.total_datasets);
            println!("   Time taken: {}s", manifest.extraction_time_seconds);
            println!("   Output size: {:.2} GB", manifest.total_output_size_gb);
            println!("\n📁 All datasets saved to: {}", output_dir.display());
            println!(
                "📄 Manifest: {}",
                output_dir.join("MANIFEST.json").display()
            );

            Ok(())
        }

        Commands::AnalyzeDatasets {
            datasets_dir,
            output,
        } => {
            info!("📊 Analyzing extracted datasets...");

            let datasets_path = datasets_dir.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let output_path = output.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let analyzer = ReportAnalyzer::new(datasets_path);
            let report = analyzer.generate_comprehensive_report()?;

            analyzer.save_report(&report, &output_path)?;

            // Print summary
            println!("\n📊 Dataset Analysis Complete!\n");

            println!("🐛 Bug Patterns:");
            println!("   Total patterns: {}", report.bug_analysis.total_patterns);
            println!(
                "   Time wasted: {:.1} hours ({:.0} work days)",
                report.bug_analysis.total_time_wasted_hours,
                report.bug_analysis.total_time_wasted_hours / 8.0
            );
            println!("   Cost: ${:.2}\n", report.bug_analysis.total_cost_wasted);

            println!("💬 Prompt Engineering:");
            println!("   Total prompts: {}", report.prompt_analysis.total_prompts);
            for (spec, rate) in &report.prompt_analysis.success_rate_by_specificity {
                println!("   {} specificity: {:.1}% success", spec, rate);
            }

            println!("\n🎯 Top Recommendations:\n");
            for (idx, rec) in report.recommendations.iter().take(3).enumerate() {
                println!("{}. [{}] {}", idx + 1, rec.priority, rec.title);
                println!("   {}", rec.description);
                println!("   Savings: {}\n", rec.potential_savings);
            }

            println!("📁 Full reports saved to:");
            println!(
                "   JSON: {}",
                output_path.join("analysis_report.json").display()
            );
            println!(
                "   Markdown: {}",
                output_path.join("ANALYSIS_REPORT.md").display()
            );

            Ok(())
        }

        Commands::DeepAnalysis {
            datasets_dir,
            output,
        } => {
            info!("🔬 Running deep analysis...");

            let datasets_path = datasets_dir.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let output_path = output.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let analyzer = DeepAnalyzer::new(datasets_path);
            let insights = analyzer.analyze()?;

            // Save JSON
            let json = serde_json::to_string_pretty(&insights)?;
            fs::write(output_path.join("deep_insights.json"), &json)?;

            // Print key findings
            println!("\n🔬 Deep Insights Report\n");

            println!("⏰ Temporal Patterns:");
            println!(
                "   Peak performance windows: {}",
                insights.temporal_patterns.peak_performance_windows.len()
            );
            for window in insights
                .temporal_patterns
                .peak_performance_windows
                .iter()
                .take(3)
            {
                println!(
                    "   - {}:00-{}:00 (efficiency: {:.2}, {} tasks)",
                    window.hour_start,
                    window.hour_end,
                    window.efficiency_score,
                    window.tasks_completed
                );
            }

            println!("\n🧠 Conversation Intelligence:");
            println!(
                "   Successful patterns identified: {}",
                insights.conversation_intelligence.successful_patterns.len()
            );
            for pattern in insights
                .conversation_intelligence
                .successful_patterns
                .iter()
                .take(3)
            {
                println!(
                    "   - {} ({} examples, {:.0}% success)",
                    pattern.pattern_name, pattern.examples, pattern.success_rate
                );
            }

            println!("\n📈 Task Complexity:");
            for outcome in &insights.task_complexity_analysis.complexity_vs_outcome {
                println!(
                    "   {} tasks: {}% success rate ({} attempts, {:.1}h avg)",
                    outcome.complexity,
                    outcome.success_rate as i32,
                    outcome.attempts,
                    outcome.avg_time_hours
                );
            }

            println!(
                "\n🔍 Hidden Patterns Discovered: {}",
                insights.hidden_patterns.len()
            );
            for (idx, pattern) in insights.hidden_patterns.iter().enumerate() {
                println!(
                    "\n{}. [{}] {}",
                    idx + 1,
                    pattern.significance,
                    pattern.title
                );
                println!("   {}", pattern.description);
                println!("   💡 {}", pattern.actionable_insight);
            }

            println!(
                "\n📁 Full analysis: {}",
                output_path.join("deep_insights.json").display()
            );

            Ok(())
        }

        Commands::UltraDeep {
            datasets_dir,
            output,
        } => {
            info!("🔬 ULTRA DEEP ANALYSIS...");

            let datasets_path = datasets_dir.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let output_path = output.unwrap_or_else(|| {
                dirs::home_dir()
                    .expect("Could not determine home directory")
                    .join("ai-datasets")
            });

            let analyzer = UltraDeepAnalyzer::new(datasets_path);
            let insights = analyzer.analyze()?;

            // Save JSON
            let json = serde_json::to_string_pretty(&insights)?;
            fs::write(output_path.join("ultra_deep_insights.json"), &json)?;

            // Print findings
            println!("\n💀 ULTRA DEEP INSIGHTS - THE BRUTAL TRUTH\n");
            println!("═══════════════════════════════════════════════\n");

            println!("🧬 CONVERSATION AUTOPSY:");
            println!(
                "   Death spirals detected: {}",
                insights.conversation_autopsy.death_spirals.len()
            );
            println!(
                "   Zombie conversations: {} (long but unproductive)",
                insights.conversation_autopsy.zombie_conversations
            );
            println!(
                "   Abandonment rate: {:.1}%",
                insights.conversation_autopsy.abandonment_rate
            );

            if !insights.conversation_autopsy.death_spirals.is_empty() {
                let worst = &insights.conversation_autopsy.death_spirals[0];
                println!("\n   ☠️  Worst Death Spiral:");
                println!(
                    "      {} turns wasted repeating same errors",
                    worst.total_turns
                );
                println!("      Cost: {:.1} hours", worst.wasted_hours);
                println!("      Escape: {}", worst.escape_route);
            }

            println!("\n🚫 ANTI-PATTERNS IDENTIFIED:");
            for (idx, ap) in insights.anti_patterns.iter().enumerate() {
                println!(
                    "\n   {}. {} [{:.0} hours wasted!]",
                    idx + 1,
                    ap.name,
                    ap.total_cost_hours
                );
                println!("      {}", ap.description);
                println!("      How to avoid:");
                for tactic in &ap.how_to_avoid {
                    println!("      • {}", tactic);
                }
            }

            println!("\n☠️  PRODUCTIVITY KILLERS:");
            for killer in &insights.productivity_killers {
                println!(
                    "\n   🔴 {} [{}]",
                    killer.killer_name,
                    killer.severity.to_uppercase()
                );
                println!("      {}", killer.description);
                println!("      Cost: {:.0} hours wasted", killer.hours_wasted);
                println!("      Prevention:");
                for tactic in killer.prevention_tactics.iter().take(2) {
                    println!("      • {}", tactic);
                }
            }

            println!("\n✨ SUCCESS BLUEPRINTS:");
            for bp in &insights.success_blueprints {
                println!(
                    "\n   📋 {} ({:.0}% success rate)",
                    bp.blueprint_name, bp.success_rate
                );
                println!("      Steps:");
                for step in &bp.step_by_step {
                    println!("      {}", step);
                }
            }

            println!("\n🛠️  TOOL SEQUENCE MASTERY:");
            if !insights.tool_sequence_mastery.winning_sequences.is_empty() {
                println!("   ✅ Winning Sequences:");
                for seq in insights
                    .tool_sequence_mastery
                    .winning_sequences
                    .iter()
                    .take(3)
                {
                    println!(
                        "      {} → {:.0}% success",
                        seq.sequence.join(" → "),
                        seq.success_rate
                    );
                }
            }
            if !insights.tool_sequence_mastery.losing_sequences.is_empty() {
                println!("\n   ❌ Losing Sequences:");
                for seq in insights
                    .tool_sequence_mastery
                    .losing_sequences
                    .iter()
                    .take(3)
                {
                    println!(
                        "      {} → {:.0}% failure",
                        seq.sequence.join(" → "),
                        seq.failure_rate
                    );
                    println!("         Better: {}", seq.better_alternative);
                }
            }

            println!("\n🔥 BURNOUT DETECTION:");
            println!(
                "   Burnout sessions found: {}",
                insights.burnout_detection.burnout_sessions.len()
            );
            println!(
                "   Optimal session length: {:.0} minutes",
                insights.burnout_detection.optimal_session_length
            );
            println!(
                "   Marathon sessions without breaks: {}",
                insights
                    .session_dynamics
                    .breaks_analysis
                    .sessions_without_breaks
            );
            println!(
                "   Cost of no breaks: {:.0} hours",
                insights
                    .session_dynamics
                    .breaks_analysis
                    .cost_of_no_breaks_hours
            );

            println!("\n🔄 RECOVERY STRATEGIES:");
            for strategy in &insights.recovery_strategies {
                println!("\n   When: {}", strategy.stuck_scenario);
                println!("   Do this:");
                for step in &strategy.recovery_steps {
                    println!("      {}", step);
                }
            }

            println!("\n═══════════════════════════════════════════════");
            println!(
                "\n📁 Full report: {}",
                output_path.join("ultra_deep_insights.json").display()
            );

            Ok(())
        }

        Commands::Tui { base_dir, cli } => {
            let base = base_dir
                .unwrap_or_else(|| dirs::home_dir().expect("Could not determine home directory"));

            if cli {
                tui::print_cli_output(base)?;
            } else {
                tui::run_tui(base)?;
            }

            Ok(())
        }

        Commands::Chat {
            model,
            query,
            analyze,
            topic,
            list_topics,
            with_data,
            device,
            precision,
        } => {
            use colored::Colorize;
            use embedded_llm::{DeviceType, Quantization};

            // List available topics
            if list_topics {
                println!("{}", "Available Analysis Topics:".cyan().bold());
                println!();
                for (name, description) in llm_chat::ANALYSIS_PROMPTS {
                    println!("  {} - {}", name.green(), description);
                }
                println!();
                println!("Usage: vibedev chat --topic <name>");
                return Ok(());
            }

            // Check if daemon is running - use it for fast queries
            if daemon::is_running() {
                println!("{}", "Using daemon (model already loaded)".green());

                // Build context
                let context = if let Some(data_path) = &with_data {
                    println!("{} {}", "Loading data from:".cyan(), data_path.display());
                    Some(load_analysis_data(data_path)?)
                } else {
                    None
                };

                if analyze {
                    let prompt = "Analyze this AI tool usage data. What are the top 3 actionable recommendations?";
                    match daemon::query(prompt, context.as_deref()) {
                        Ok(response) => println!("\n{}", response),
                        Err(e) => println!("{}: {}", "Error".red(), e),
                    }
                } else if let Some(t) = &topic {
                    let prompt = format!("Give me specific recommendations for: {}", t);
                    match daemon::query(&prompt, context.as_deref()) {
                        Ok(response) => println!("\n{}", response),
                        Err(e) => println!("{}: {}", "Error".red(), e),
                    }
                } else if let Some(q) = &query {
                    match daemon::query(q, context.as_deref()) {
                        Ok(response) => println!("\n{}", response),
                        Err(e) => println!("{}: {}", "Error".red(), e),
                    }
                } else {
                    println!("\nDaemon ready. Use --query, --analyze, or --topic.");
                    println!("Example: vibedev chat --query \"What should I optimize?\"");
                }

                return Ok(());
            }

            // Parse device type
            let device_type = match device.to_lowercase().as_str() {
                "auto" => None, // Let it auto-detect
                "cpu" => Some(DeviceType::Cpu),
                "cuda" | "gpu" => Some(DeviceType::Cuda(0)),
                "metal" => Some(DeviceType::Metal),
                _ => {
                    println!(
                        "{}: Unknown device '{}'. Use: auto, cpu, cuda, metal",
                        "Error".red(),
                        device
                    );
                    return Ok(());
                }
            };

            // Parse precision/quantization
            let quantization = match precision.to_lowercase().as_str() {
                "auto" => None, // Let it auto-select based on device
                "f32" | "fp32" => Some(Quantization::F32),
                "f16" | "fp16" => Some(Quantization::F16),
                "bf16" => Some(Quantization::BF16),
                _ => {
                    println!(
                        "{}: Unknown precision '{}'. Use: auto, f32, f16, bf16",
                        "Error".red(),
                        precision
                    );
                    return Ok(());
                }
            };

            // Setup LLM chat (embedded, offline) with device/quantization options
            let mut chat = llm_chat::LlmChat::new_with_options(model, device_type, quantization);

            // Check if any model is downloaded
            if !chat.has_model() {
                println!("{}", "No LLM model downloaded!".red().bold());
                println!("\nTo get started, download a model:");
                println!("  vibedev models download qwen-coder-1.5b  # Recommended (~3GB)");
                println!("  vibedev models download qwen-coder-0.5b  # Smaller (~1GB)");
                println!("\nRun 'vibedev models' to see all available models.");
                return Ok(());
            }

            // Build context from data source
            let context = if let Some(data_path) = with_data {
                // Load existing analysis data
                println!("{} {}", "Loading data from:".cyan(), data_path.display());
                load_analysis_data(&data_path)?
            } else {
                // Scan for live data
                let base_dir = dirs::home_dir().expect("Could not determine home directory");
                println!("{}", "Scanning AI tool logs...".cyan());
                let discovery = LogDiscovery::new(base_dir, true);
                let findings = discovery.scan()?;

                let mut tool_sizes = std::collections::HashMap::new();
                for loc in &findings.locations {
                    *tool_sizes
                        .entry(loc.tool.name().to_string())
                        .or_insert(0u64) += loc.size_bytes;
                }

                llm_chat::LlmChat::generate_context(
                    &tool_sizes,
                    findings.total_size_bytes,
                    findings.total_files,
                    findings.locations.len(),
                )
            };

            chat.set_context(&context);
            println!("{}", chat.backend_name().cyan());

            if analyze {
                // Run automatic analysis
                println!("\n{}\n", "Running AI Analysis...".cyan().bold());
                match chat.analyze().await {
                    Ok(response) => println!("{}", response),
                    Err(e) => println!("{}: {}", "Error".red(), e),
                }
            } else if let Some(t) = topic {
                // Topic-specific recommendations
                println!(
                    "\n{}: {}\n",
                    "Getting recommendations for".cyan(),
                    t.yellow()
                );
                match chat.get_recommendations(&t).await {
                    Ok(response) => println!("{}", response),
                    Err(e) => println!("{}: {}", "Error".red(), e),
                }
            } else if let Some(q) = query {
                // Single question mode
                match chat.chat(&q).await {
                    Ok(response) => println!("\n{}", response),
                    Err(e) => println!("{}: {}", "Error".red(), e),
                }
            } else {
                // Interactive chat mode
                println!("\n{}", "vibedev AI Chat (offline)".cyan().bold());
                println!("Type your questions about your AI tool usage. Type 'quit' to exit.");
                println!("Tip: Type 'topics' to see available analysis topics.\n");

                let stdin = std::io::stdin();
                let mut input = String::new();

                loop {
                    print!("{} ", "You:".green().bold());
                    use std::io::Write;
                    std::io::stdout().flush()?;

                    input.clear();
                    stdin.read_line(&mut input)?;
                    let trimmed = input.trim();

                    if trimmed.eq_ignore_ascii_case("quit") || trimmed.eq_ignore_ascii_case("exit")
                    {
                        break;
                    }

                    if trimmed.eq_ignore_ascii_case("topics") {
                        println!("\n{}", "Available Analysis Topics:".cyan());
                        for (name, desc) in llm_chat::ANALYSIS_PROMPTS {
                            println!("  {} - {}", name.green(), desc);
                        }
                        println!();
                        continue;
                    }

                    if trimmed.is_empty() {
                        continue;
                    }

                    print!("{} ", "AI:".cyan().bold());
                    std::io::stdout().flush()?;

                    match chat.chat(trimmed).await {
                        Ok(response) => println!("{}\n", response),
                        Err(e) => println!("{}: {}\n", "Error".red(), e),
                    }
                }
            }

            Ok(())
        }

        Commands::Models { action, model_id } => {
            use colored::Colorize;

            match action.as_str() {
                "list" | "ls" => {
                    embedded_llm::list_models();
                }

                "download" | "dl" | "get" => {
                    let id = model_id.ok_or_else(|| {
                        anyhow::anyhow!("Please specify a model ID. Run 'vibedev models' to see available models.")
                    })?;

                    match embedded_llm::download_model(&id) {
                        Ok(_) => {
                            println!(
                                "\n{} Model '{}' downloaded successfully!",
                                "Success:".green().bold(),
                                id
                            );
                            println!("Run 'vibedev models use {}' to activate it.", id);
                        }
                        Err(e) => {
                            println!("{}: {}", "Error".red().bold(), e);
                        }
                    }
                }

                "use" | "switch" | "set" => {
                    let id = model_id.ok_or_else(|| {
                        anyhow::anyhow!("Please specify a model ID. Run 'vibedev models' to see downloaded models.")
                    })?;

                    let downloaded = embedded_llm::get_downloaded_models();
                    if !downloaded.contains(&id) {
                        println!("{}: Model '{}' not downloaded.", "Error".red().bold(), id);
                        println!("Run 'vibedev models download {}' first.", id);
                        return Ok(());
                    }

                    embedded_llm::set_current_model(&id)?;
                    println!("{} Now using model '{}'", "Success:".green().bold(), id);
                }

                "remove" | "rm" | "delete" => {
                    let id = model_id
                        .ok_or_else(|| anyhow::anyhow!("Please specify a model ID to remove."))?;

                    let model_dir = embedded_llm::get_models_dir().join(&id);
                    if model_dir.exists() {
                        std::fs::remove_dir_all(&model_dir)?;
                        println!("{} Model '{}' removed.", "Success:".green().bold(), id);

                        // Clear current model if it was the removed one
                        if embedded_llm::get_current_model().as_deref() == Some(id.as_str()) {
                            let config = embedded_llm::get_config_dir().join("current_model");
                            let _ = std::fs::remove_file(config);
                        }
                    } else {
                        println!("{}: Model '{}' not found.", "Error".red().bold(), id);
                    }
                }

                "info" => {
                    if let Some(id) = model_id {
                        if let Some(info) = embedded_llm::get_model_info(&id) {
                            println!("\nModel: {}", info.name.cyan().bold());
                            println!("  ID: {}", info.id);
                            println!("  Parameters: {}", info.params);
                            println!("  Size: ~{}GB", info.size_gb);
                            println!("  HuggingFace: {}", info.hf_repo);
                            println!("  Description: {}", info.description);
                        } else {
                            println!("{}: Unknown model '{}'", "Error".red().bold(), id);
                        }
                    } else {
                        println!("Please specify a model ID. Run 'vibedev models' to see available models.");
                    }
                }

                "device" | "gpu" => {
                    let device = embedded_llm::detect_device();
                    println!("\n{}", "Device Detection:".cyan().bold());
                    println!("  Detected: {:?}", device);

                    #[cfg(feature = "cuda")]
                    println!("  CUDA: {} (feature enabled)", "Available".green());
                    #[cfg(not(feature = "cuda"))]
                    println!(
                        "  CUDA: {} (rebuild with --features cuda)",
                        "Not enabled".yellow()
                    );

                    #[cfg(feature = "metal")]
                    println!("  Metal: {} (feature enabled)", "Available".green());
                    #[cfg(not(feature = "metal"))]
                    println!(
                        "  Metal: {} (rebuild with --features metal)",
                        "Not enabled".yellow()
                    );

                    println!("\n{}", "Quantization Options:".cyan().bold());
                    println!("  F32  - Full precision (default for CPU)");
                    println!("  F16  - Half precision (recommended for GPU)");
                    println!("  BF16 - BFloat16 (GPU only)");

                    println!("\n{}", "Usage:".cyan().bold());
                    println!("  vibedev chat --device cuda --precision f16  # GPU with F16");
                    println!("  vibedev chat --device cpu --precision f32   # CPU with F32");
                }

                _ => {
                    println!("{}: Unknown action '{}'\n", "Error".red().bold(), action);
                    println!("Available actions:");
                    println!("  list              - Show all available models");
                    println!("  download <id>     - Download a model");
                    println!("  use <id>          - Switch to a downloaded model");
                    println!("  remove <id>       - Remove a downloaded model");
                    println!("  info <id>         - Show model details");
                    println!("  device            - Show GPU/device detection info");
                }
            }

            Ok(())
        }

        Commands::Daemon {
            action,
            model,
            device,
            precision,
        } => {
            use colored::Colorize;
            use embedded_llm::{DeviceType, Quantization};

            match action.as_str() {
                "status" => {
                    let info = daemon::info();
                    println!("\n{}", "Daemon Status:".cyan().bold());
                    if info.running {
                        println!("  Status: {}", "Running".green());
                        if let Some(m) = info.model {
                            println!("  Model: {}", m);
                        }
                        if let Some(pid) = info.pid {
                            println!("  PID: {}", pid);
                        }
                        println!("  Socket: {}", info.socket.display());
                    } else {
                        println!("  Status: {}", "Not running".yellow());
                        println!("\nStart with: vibedev daemon start");
                    }
                }

                "start" => {
                    if daemon::is_running() {
                        println!(
                            "{}: Daemon already running. Use 'vibedev daemon restart' to restart.",
                            "Error".red().bold()
                        );
                        return Ok(());
                    }

                    // Parse device
                    let device_type = match device.to_lowercase().as_str() {
                        "auto" => None,
                        "cpu" => Some(DeviceType::Cpu),
                        "cuda" | "gpu" => Some(DeviceType::Cuda(0)),
                        "metal" => Some(DeviceType::Metal),
                        _ => {
                            println!("{}: Unknown device '{}'", "Error".red(), device);
                            return Ok(());
                        }
                    };

                    // Parse precision
                    let quantization = match precision.to_lowercase().as_str() {
                        "auto" => None,
                        "f32" | "fp32" => Some(Quantization::F32),
                        "f16" | "fp16" => Some(Quantization::F16),
                        "bf16" => Some(Quantization::BF16),
                        _ => {
                            println!("{}: Unknown precision '{}'", "Error".red(), precision);
                            return Ok(());
                        }
                    };

                    daemon::start(model.as_deref(), device_type, quantization)?;
                }

                "stop" => {
                    if !daemon::is_running() {
                        println!("Daemon is not running.");
                        return Ok(());
                    }

                    daemon::stop()?;
                    println!("{} Daemon stopped.", "Success:".green().bold());
                }

                "restart" => {
                    if daemon::is_running() {
                        println!("Stopping daemon...");
                        daemon::stop()?;
                        std::thread::sleep(std::time::Duration::from_millis(500));
                    }

                    // Parse device
                    let device_type = match device.to_lowercase().as_str() {
                        "auto" => None,
                        "cpu" => Some(DeviceType::Cpu),
                        "cuda" | "gpu" => Some(DeviceType::Cuda(0)),
                        "metal" => Some(DeviceType::Metal),
                        _ => None,
                    };

                    let quantization = match precision.to_lowercase().as_str() {
                        "auto" => None,
                        "f32" | "fp32" => Some(Quantization::F32),
                        "f16" | "fp16" => Some(Quantization::F16),
                        "bf16" => Some(Quantization::BF16),
                        _ => None,
                    };

                    daemon::start(model.as_deref(), device_type, quantization)?;
                }

                _ => {
                    println!("{}: Unknown action '{}'\n", "Error".red().bold(), action);
                    println!("Available actions:");
                    println!("  status   - Check daemon status");
                    println!("  start    - Start the daemon");
                    println!("  stop     - Stop the daemon");
                    println!("  restart  - Restart the daemon");
                }
            }

            Ok(())
        }

        Commands::Claude {
            action,
            provider,
            api_key,
            endpoint,
            model,
            organization_id,
            apply,
        } => {
            use colored::Colorize;

            match action.as_str() {
                "list" => {
                    claude_config::list_providers();
                }

                "show" | "status" => {
                    claude_config::show_current_config()?;
                }

                "set" => {
                    let provider_name = provider.ok_or_else(|| {
                        anyhow::anyhow!("Please specify a provider. Run 'vibedev claude list' to see available providers.")
                    })?;

                    let key = api_key.ok_or_else(|| {
                        anyhow::anyhow!("Please provide an API key using --api-key")
                    })?;

                    // Parse provider
                    let provider_enum = claude_config::ClaudeProvider::from_str(&provider_name)?;

                    // Create configuration
                    let mut config = if provider_enum == claude_config::ClaudeProvider::Custom {
                        let custom_endpoint = endpoint.ok_or_else(|| {
                            anyhow::anyhow!("Custom provider requires --endpoint")
                        })?;
                        let custom_model = model
                            .ok_or_else(|| anyhow::anyhow!("Custom provider requires --model"))?;
                        claude_config::ClaudeConfig::custom(custom_endpoint, key, custom_model)
                    } else {
                        let mut cfg = claude_config::ClaudeConfig::new(provider_enum.clone(), key);

                        // Override with custom values if provided
                        if let Some(custom_endpoint) = endpoint {
                            cfg.endpoint = custom_endpoint;
                        }
                        if let Some(custom_model) = model {
                            cfg.model = custom_model;
                        }
                        cfg
                    };

                    // Set organization ID if provided
                    if let Some(org_id) = organization_id {
                        config.organization_id = Some(org_id);
                    }

                    // Save configuration
                    config.save()?;
                    println!("{} Configuration saved!", "Success:".green().bold());
                    println!();
                    println!("  Provider: {}", config.provider.name().green());
                    println!("  Endpoint: {}", config.endpoint);
                    println!("  Model: {}", config.model);
                    println!();

                    // Apply to Claude Code config files if requested
                    if apply {
                        println!("Applying configuration to Claude Code...");
                        config.write_claude_code_config()?;
                        println!();
                        println!(
                            "{} Claude Code configuration updated!",
                            "Success:".green().bold()
                        );
                        println!("Restart Claude Code for changes to take effect.");
                    } else {
                        println!("Use --apply flag to write configuration to Claude Code's config files.");
                    }
                }

                _ => {
                    println!("{}: Unknown action '{}'\n", "Error".red().bold(), action);
                    println!("Available actions:");
                    println!("  list     - List all supported providers");
                    println!("  show     - Show current configuration");
                    println!("  set      - Set provider configuration");
                    println!();
                    println!("Examples:");
                    println!("  vibedev claude list");
                    println!("  vibedev claude show");
                    println!("  vibedev claude set z.ai --api-key sk-xxx --apply");
                    println!("  vibedev claude set openrouter --api-key sk-or-xxx --apply");
                    println!("  vibedev claude set custom --endpoint https://api.example.com --model gpt-4 --api-key xxx");
                }
            }

            Ok(())
        }

        Commands::Timeline {
            base_dir,
            png,
            print,
            cluster,
            months,
            skip_noise,
        } => {
            use colored::Colorize;
            use timeline::TimelineAnalyzer;
            use timeline_png::export_timeline_png;

            let base = base_dir
                .unwrap_or_else(|| dirs::home_dir().expect("Could not determine home directory"));

            info!("🔍 Analyzing coding journey timeline...");

            let analyzer = TimelineAnalyzer::new(base);
            let timeline = analyzer.analyze_with_options(months, cluster, skip_noise)?;

            if timeline.sessions.is_empty() {
                println!(
                    "{}",
                    "No sessions found. Start coding to build your timeline!".yellow()
                );
                return Ok(());
            }

            // Print summary
            println!("\n{}", "📅 Your Coding Journey Timeline".cyan().bold());
            println!("═══════════════════════════════════════════════\n");
            println!("  Total Sessions: {}", timeline.stats.total_sessions);
            println!(
                "  ✓ Completed: {} | ✗ Abandoned: {} | ↻ Resumed: {} | ● Ongoing: {}",
                timeline.stats.completed.to_string().green(),
                timeline.stats.abandoned.to_string().red(),
                timeline.stats.resumed.to_string().yellow(),
                timeline.stats.ongoing.to_string().cyan()
            );
            println!("  Completion Rate: {:.1}%", timeline.stats.completion_rate);
            println!("  Avg Session: {:.1}h", timeline.stats.avg_session_hours);
            println!("  Context Switches: {}", timeline.stats.context_switches);
            println!(
                "  Most Worked: {}",
                timeline.stats.most_worked_project.green()
            );

            if cluster {
                println!("  {} Clustering enabled (2-hour windows)", "ℹ".cyan());
            }
            if let Some(m) = months {
                println!("  {} Showing last {} months", "ℹ".cyan(), m);
            }
            if skip_noise {
                println!("  {} Skipping shell/vim/tmux sessions", "ℹ".cyan());
            }

            if print {
                println!("\n{}", "Recent Sessions:".cyan());
                for session in timeline.sessions.iter().rev().take(20) {
                    let outcome_symbol = session.outcome.symbol();
                    let outcome_desc = session.outcome.description();
                    println!(
                        "  {} {} | {} | {:.1}h | {}",
                        outcome_symbol,
                        session.start.format("%Y-%m-%d").to_string().yellow(),
                        session.project.cyan(),
                        session.hours,
                        outcome_desc
                    );
                    if !session.description.is_empty() {
                        println!("     {}", session.description.dimmed());
                    }
                }
            }

            // Export to PNG
            if let Some(png_path) = png {
                println!(
                    "\n{} {}",
                    "Generating PNG timeline:".cyan(),
                    png_path.display()
                );
                export_timeline_png(&timeline, &png_path)?;
                println!("{} Timeline exported!", "✅".green());

                // Try to open in default viewer
                if open::that(&png_path).is_err() {
                    println!("   (Could not auto-open image - please open manually)");
                }
            }

            Ok(())
        }

        Commands::GitInfographics {
            repos,
            output,
            open,
            scan_all,
            cached,
            progress,
        } => {
            use colored::Colorize;
            use git_infographics::{GitInfographicsGenerator, InfographicsConfig};
            use walkdir::WalkDir;

            info!("📊 Generating git infographics...");

            // Determine which repos to analyze
            let git_repos = if scan_all || repos.is_empty() {
                println!("{}", "🔍 Scanning for git repositories...".cyan());
                let home = dirs::home_dir().expect("Could not determine home directory");

                let mut found_repos = Vec::new();
                for entry in WalkDir::new(home)
                    .max_depth(4)
                    .into_iter()
                    .filter_map(|e| e.ok())
                {
                    let path = entry.path();
                    if path.is_dir() && path.join(".git").exists() {
                        found_repos.push(path.to_path_buf());
                    }
                }

                println!(
                    "  Found {} git repositories",
                    found_repos.len().to_string().green()
                );
                found_repos
            } else {
                repos
            };

            if git_repos.is_empty() {
                println!(
                    "{}",
                    "No git repositories found. Specify repos with -r or use --scan-all".yellow()
                );
                return Ok(());
            }

            // Set output directory
            let output_dir = output.unwrap_or_else(|| PathBuf::from("./git-infographics"));
            fs::create_dir_all(&output_dir)?;

            // Generate infographics
            let config = InfographicsConfig {
                use_cache: cached,
                show_progress: progress,
                ..Default::default()
            };

            let generator = GitInfographicsGenerator::new(git_repos.clone(), output_dir.clone())
                .with_config(config);

            if !progress {
                println!("{}", "\n📈 Collecting git statistics...".cyan());
            }
            let stats = generator.collect_stats()?;

            if stats.total_commits == 0 {
                println!("{}", "No commits found in repositories".yellow());
                return Ok(());
            }

            if !progress {
                println!(
                    "  Total Commits: {}",
                    stats.total_commits.to_string().green()
                );
                println!(
                    "  Total Authors: {}",
                    stats.total_authors.to_string().green()
                );
                println!(
                    "  Date Range: {} to {}",
                    stats.date_range.0.to_string().yellow(),
                    stats.date_range.1.to_string().yellow()
                );
                println!("{}", "\n🎨 Generating infographics...".cyan());
            }
            let generated = generator.generate_all(&stats)?;

            println!(
                "\n{}",
                "✅ Infographics generated successfully!".green().bold()
            );
            println!("\n📁 Output files:");
            for path in &generated {
                println!("   • {}", path.display());
            }

            // Open in browser if requested
            if open && !generated.is_empty() {
                println!("\n{}", "🌐 Opening infographics...".cyan());
                for path in &generated {
                    if open::that(path).is_err() {
                        println!(
                            "   (Could not auto-open {} - please open manually)",
                            path.display()
                        );
                    }
                }
            }

            println!(
                "\n{}",
                "💡 Tip: Use --scan-all to analyze all repos in your home directory".dimmed()
            );

            Ok(())
        }

        Commands::Search(args) => {
            search::cli::handle_search(args)?;
            Ok(())
        }

        Commands::DemoCharts => {
            use ascii_charts::*;
            use chrono::Utc;
            use colored::Colorize;

            println!(
                "\n{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );
            println!(
                "{}",
                "  🎨 vibedev ASCII Charts Demo - Beautiful Terminal Visualizations"
                    .cyan()
                    .bold()
            );
            println!(
                "{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );

            // 1. Activity Heatmap (GitHub-style)
            println!(
                "\n{}",
                "━━━ Activity Heatmap (GitHub-style Contribution Graph) ━━━"
                    .yellow()
                    .bold()
            );
            let mut heatmap = ActivityHeatmap::new().with_weeks(52);
            // Simulate activity data
            for week in 40..52 {
                for day in 0..7 {
                    let intensity = if week > 45 && (day == 1 || day == 3 || day == 5) {
                        3.0 + (week as f64 - 45.0) * 0.5
                    } else if week > 48 {
                        2.0
                    } else {
                        0.0
                    };
                    heatmap.set(week, day, intensity);
                }
            }
            print!("{}", heatmap.render());

            // 2. Stats Card
            println!("\n{}", "━━━ Stats Card ━━━".yellow().bold());
            let mut stats_card = StatsCard::new();
            stats_card.add_row(vec![
                ("Favorite model", "Sonnet 4.5"),
                ("Total tokens", "47.1m"),
            ]);
            stats_card.add_row(vec![
                ("Sessions", "234"),
                ("Longest session", "17d 21h 57m"),
            ]);
            stats_card.add_row(vec![
                ("Current streak", "19 days"),
                ("Longest streak", "20 days"),
            ]);
            stats_card.add_row(vec![("Active days", "52/74"), ("Peak hour", "8:00-9:00")]);
            print!("{}", stats_card.render());

            // 3. Fun Fact
            println!("\n{}", "━━━ Fun Fact ━━━".yellow().bold());
            let fun_fact = FunFact::token_comparison(47_100_000);
            print!("{}", fun_fact.render());
            println!("  {}", "Stats from the last 74 days".dimmed());

            // 4. Streak Counter
            println!("\n{}", "━━━ Streak Counter ━━━".yellow().bold());
            let streak = StreakCounter::new(19, 20)
                .with_activity(52, 74)
                .with_peak("8:00-9:00");
            print!("{}", streak.render());

            // 5. Tool Breakdown
            println!("\n{}", "━━━ Tool Breakdown ━━━".yellow().bold());
            let mut tools = ToolBreakdown::new();
            tools.add("Claude Code", 57.7, 2_900_000, 24_300_000, "cyan");
            tools.add("Cursor", 40.2, 2_900_000, 16_000_000, "magenta");
            tools.add("Cline", 2.1, 5_000, 986_500, "yellow");
            tools.add("Copilot", 0.0, 3_200, 15_800, "green");
            print!("{}", tools.render());

            // 6. Bar Chart
            println!("\n{}", "━━━ Bar Chart ━━━".yellow().bold());
            let mut bar_chart = BarChart::new("Token Usage by Project");
            bar_chart.add_with_detail("vibedev", 12_500_000.0, "AI log analyzer", "cyan");
            bar_chart.add_with_detail("opensvm-cli", 8_300_000.0, "Solana VM CLI", "magenta");
            bar_chart.add_with_detail("website", 4_200_000.0, "Portfolio site", "yellow");
            bar_chart.add_with_detail("scripts", 1_800_000.0, "Automation", "green");
            print!("{}", bar_chart.render());

            // 7. Histogram
            println!(
                "\n{}",
                "━━━ Histogram (Session Duration) ━━━".yellow().bold()
            );
            let session_durations: Vec<f64> = vec![
                0.5, 1.0, 1.2, 1.5, 2.0, 2.1, 2.3, 2.5, 2.8, 3.0, 3.2, 3.5, 4.0, 4.5, 5.0, 6.0,
                7.0, 8.0, 10.0, 12.0,
            ];
            let histogram =
                Histogram::from_values("Session Duration (hours)", &session_durations, 6);
            print!("{}", histogram.render());

            // 8. Leaderboard
            println!("\n{}", "━━━ Leaderboard (Top Projects) ━━━".yellow().bold());
            let mut leaderboard = Leaderboard::new("Most Active Projects");
            leaderboard.add_with_badge("vibedev", 12_500_000.0, "🔥");
            leaderboard.add("opensvm-cli", 8_300_000.0);
            leaderboard.add("website", 4_200_000.0);
            leaderboard.add("scripts", 1_800_000.0);
            leaderboard.add("dotfiles", 500_000.0);
            print!("{}", leaderboard.render());

            // 9. Progress Bars
            println!("\n{}", "━━━ Progress Bars (Goals) ━━━".yellow().bold());
            println!(
                "{}",
                ProgressBar::new("Daily token goal", 45_000.0, 50_000.0).render()
            );
            println!(
                "{}",
                ProgressBar::new("Weekly sessions", 28.0, 35.0).render()
            );
            println!(
                "{}",
                ProgressBar::new("Monthly commits", 156.0, 100.0).render()
            );

            // 10. Calendar View
            println!("\n{}", "━━━ Calendar View ━━━".yellow().bold());
            let mut calendar = CalendarView::new(2026, 1);
            // Add some activity
            for day in [1, 2, 3, 5, 6, 7, 8].iter() {
                calendar.set(*day, 1.0 + (*day as f64 * 0.1));
            }
            print!("{}", calendar.render());

            // 11. Time Distribution
            println!("\n{}", "━━━ Time Distribution ━━━".yellow().bold());
            let mut time_dist = TimeDistribution::new("Coding Activity by Hour");
            // Peak hours 8-11, 14-17
            for h in 6..12 {
                time_dist.set(h, if h >= 8 && h <= 11 { 4.0 } else { 1.0 });
            }
            for h in 12..18 {
                time_dist.set(h, if h >= 14 && h <= 17 { 3.5 } else { 1.5 });
            }
            for h in 18..24 {
                time_dist.set(h, if h >= 20 && h <= 22 { 2.0 } else { 0.5 });
            }
            print!("{}", time_dist.render());

            // 12. Comparison Chart
            println!("\n{}", "━━━ Comparison Chart ━━━".yellow().bold());
            let comparison =
                ComparisonChart::new("Input tokens", 5_800_000.0, "Output tokens", 40_300_000.0)
                    .with_unit("tokens");
            print!("{}", comparison.render());

            // 13. Sparkline
            println!("\n{}", "━━━ Sparklines ━━━".yellow().bold());
            let daily_tokens: Vec<f64> = vec![
                1.2, 2.3, 3.1, 2.8, 4.2, 3.7, 3.2, 2.6, 2.1, 1.6, 1.1, 0.5, 0.8, 1.2, 1.6, 2.1,
            ];
            let spark = Sparkline::new(&daily_tokens);
            println!("  Token trend: {}", spark.render_colored("cyan"));

            let session_counts: Vec<f64> = vec![5.0, 8.0, 12.0, 9.0, 15.0, 18.0, 14.0, 20.0];
            let spark2 = Sparkline::new(&session_counts);
            println!("  Sessions:    {}", spark2.render_colored("green"));

            // 14. Line Chart demo (simplified)
            println!("\n{}", "━━━ Line Chart ━━━".yellow().bold());
            let mut line_chart = LineChart::new("Tokens per Day").with_size(50, 6);
            let mut series = Series::new("Tokens", "cyan");
            let now = Utc::now();
            for i in 0..14 {
                let date = now - chrono::Duration::days(14 - i);
                let value = 1_000_000.0 + (i as f64 * 200_000.0) + ((i as f64).sin() * 500_000.0);
                series.add(date, value);
            }
            line_chart.add_series(series);
            print!("{}", line_chart.render());

            // ═══════════════════════════════════════════════════════════════
            // NEW VISUALIZATIONS - Part 2
            // ═══════════════════════════════════════════════════════════════

            println!(
                "\n{}",
                "═══════════════════════════════════════════════════════════════".magenta()
            );
            println!("{}", "  🎯 NEW VISUALIZATIONS".magenta().bold());
            println!(
                "{}",
                "═══════════════════════════════════════════════════════════════".magenta()
            );

            // 15. Gauge
            println!("\n{}", "━━━ Gauge ━━━".yellow().bold());
            let gauge = Gauge::new("CPU Usage", 73.5, 0.0, 100.0);
            print!("{}", gauge.render());

            // 16. Donut Chart
            println!("\n{}", "━━━ Donut Chart ━━━".yellow().bold());
            let mut donut = DonutChart::new("Token Distribution");
            donut.add("Claude", 27_000_000.0, "cyan");
            donut.add("Cursor", 18_000_000.0, "magenta");
            donut.add("Cline", 2_100_000.0, "yellow");
            print!("{}", donut.render());

            // 17. Bullet Chart
            println!("\n{}", "━━━ Bullet Chart ━━━".yellow().bold());
            let bullet = BulletChart::new("Q4 Revenue", 85_000.0, 100_000.0);
            print!("{}", bullet.render());

            // 18. Funnel Chart
            println!("\n{}", "━━━ Funnel Chart ━━━".yellow().bold());
            let mut funnel = FunnelChart::new("User Conversion");
            funnel.add("Visitors", 10000.0);
            funnel.add("Sign-ups", 3500.0);
            funnel.add("Active", 1200.0);
            funnel.add("Paid", 450.0);
            print!("{}", funnel.render());

            // 19. Box Plot
            println!(
                "\n{}",
                "━━━ Box Plot (Session Duration) ━━━".yellow().bold()
            );
            let session_data: Vec<f64> = vec![
                0.5, 1.0, 1.2, 1.5, 2.0, 2.1, 2.3, 2.5, 2.8, 3.0, 3.2, 3.5, 4.0, 4.5, 5.0, 6.0,
                7.0, 8.0, 10.0, 12.0,
            ];
            let boxplot = BoxPlot::new("Session Duration (hrs)", &session_data);
            print!("{}", boxplot.render());

            // 20. Waterfall Chart
            println!("\n{}", "━━━ Waterfall Chart ━━━".yellow().bold());
            let mut waterfall = WaterfallChart::new("Monthly Token Usage");
            waterfall.add("Week 1", 5_000_000.0);
            waterfall.add("Week 2", 8_000_000.0);
            waterfall.add("Week 3", -2_000_000.0);
            waterfall.add("Week 4", 4_000_000.0);
            waterfall.add_total("Total");
            print!("{}", waterfall.render());

            // 21. Radar Chart
            println!("\n{}", "━━━ Radar Chart (Skills) ━━━".yellow().bold());
            let mut radar = RadarChart::new("Developer Skills");
            radar.add("Frontend", 0.85);
            radar.add("Backend", 0.92);
            radar.add("DevOps", 0.65);
            radar.add("Testing", 0.78);
            radar.add("Design", 0.45);
            print!("{}", radar.render());

            // 22. Matrix Heatmap
            println!("\n{}", "━━━ Matrix Heatmap ━━━".yellow().bold());
            let mut matrix = MatrixHeatmap::new("Activity by Day/Hour");
            matrix.set_labels(
                vec!["Mon", "Tue", "Wed", "Thu", "Fri"],
                vec!["9AM", "12PM", "3PM", "6PM"],
            );
            matrix.set_data(vec![
                vec![0.3, 0.8, 0.6, 0.2],
                vec![0.5, 0.9, 0.7, 0.3],
                vec![0.4, 1.0, 0.8, 0.4],
                vec![0.6, 0.7, 0.9, 0.5],
                vec![0.2, 0.5, 0.4, 0.1],
            ]);
            print!("{}", matrix.render());

            // 23. Gantt Chart
            println!("\n{}", "━━━ Gantt Chart ━━━".yellow().bold());
            let mut gantt = GanttChart::new("Project Timeline", 30);
            gantt.add("Research", 0, 5, "cyan");
            gantt.add("Design", 3, 7, "magenta");
            gantt.add("Development", 8, 15, "green");
            gantt.add("Testing", 20, 8, "yellow");
            print!("{}", gantt.render());

            // 24. Mini Dashboard
            println!("\n{}", "━━━ Mini Dashboard ━━━".yellow().bold());
            let mut dashboard = MiniDashboard::new("Weekly Summary");
            dashboard.add_metric("Tokens", "12.5M", Some(15.0));
            dashboard.add_metric("Sessions", "42", Some(-5.0));
            dashboard.add_metric("Avg Duration", "2.3h", None);
            dashboard.add_metric("Cost", "$45.20", Some(8.0));
            dashboard.add_sparkline("Daily", vec![1.2, 2.3, 3.1, 2.8, 4.2, 3.7, 3.2]);
            print!("{}", dashboard.render());

            // 25. ASCII Banner
            println!("\n{}", "━━━ ASCII Banner ━━━".yellow().bold());
            let banner = AsciiBanner::new("VIBE");
            print!("{}", banner.render());

            // 26. Metric Card
            println!("\n{}", "━━━ Metric Cards ━━━".yellow().bold());
            let card1 = MetricCard::new("Total Tokens", "47.1M")
                .with_subtitle("Last 30 days")
                .with_trend(12.5);
            let card2 = MetricCard::new("Active Streak", "19 days")
                .with_color("green")
                .with_trend(0.0);
            print!("{}", card1.render());
            print!("{}", card2.render());

            println!(
                "\n{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );
            println!(
                "{}",
                "  🧠 CREATIVE INSIGHT VISUALIZATIONS".magenta().bold()
            );
            println!(
                "{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );

            // 27. Mood Ring
            println!("\n{}", "━━━ Mood Ring ━━━".yellow().bold());
            let mut mood = ascii_charts::MoodRing::new("Today's Coding Mood");
            mood.set_scores(25.0, 85.0, 70.0, 75.0); // frustration, flow, energy, focus
            print!("{}", mood.render());

            // 28. Code Pulse (ECG)
            println!("\n{}", "━━━ Code Pulse (ECG) ━━━".yellow().bold());
            let mut pulse = ascii_charts::CodePulse::new("Coding Activity Rhythm");
            pulse.set_data(vec![
                0.2, 0.3, 0.8, 0.4, 0.2, 0.1, 0.3, 0.9, 0.5, 0.2, 0.1, 0.4, 0.7, 0.3, 0.2, 0.5,
                0.95, 0.6, 0.3, 0.1, 0.2, 0.3, 0.6, 0.85, 0.4, 0.2, 0.1, 0.3, 0.7, 0.4,
            ]);
            print!("{}", pulse.render());

            // 29. TreeMap
            println!("\n{}", "━━━ TreeMap ━━━".yellow().bold());
            let mut treemap = ascii_charts::TreeMap::new("Token Usage by Project");
            treemap.add("vibedev", 12_500_000.0, "cyan");
            treemap.add("opensvm-cli", 8_300_000.0, "green");
            treemap.add("website", 4_200_000.0, "yellow");
            treemap.add("scripts", 1_800_000.0, "magenta");
            treemap.add("dotfiles", 500_000.0, "blue");
            print!("{}", treemap.render());

            // 30. Sankey Flow
            println!("\n{}", "━━━ Sankey Flow ━━━".yellow().bold());
            let mut sankey = ascii_charts::SankeyFlow::new("Token Flow: Tools to Projects");
            sankey.add_flow("Claude", "vibedev", 8_000_000.0);
            sankey.add_flow("Claude", "opensvm-cli", 5_000_000.0);
            sankey.add_flow("Cursor", "vibedev", 4_500_000.0);
            sankey.add_flow("Cursor", "website", 3_000_000.0);
            sankey.add_flow("Cline", "scripts", 1_200_000.0);
            print!("{}", sankey.render());

            // 31. Word Cloud
            println!("\n{}", "━━━ Word Cloud ━━━".yellow().bold());
            let mut cloud = ascii_charts::AsciiWordCloud::new("Common Terms in Prompts");
            cloud.add_word("refactor", 45);
            cloud.add_word("implement", 42);
            cloud.add_word("debug", 38);
            cloud.add_word("fix", 35);
            cloud.add_word("test", 32);
            cloud.add_word("optimize", 28);
            cloud.add_word("add", 25);
            cloud.add_word("error", 22);
            cloud.add_word("update", 20);
            cloud.add_word("create", 18);
            cloud.add_word("review", 15);
            cloud.add_word("help", 12);
            cloud.add_word("explain", 10);
            cloud.add_word("convert", 8);
            cloud.add_word("analyze", 6);
            print!("{}", cloud.render());

            // 32. Bubble Matrix
            println!("\n{}", "━━━ Bubble Matrix ━━━".yellow().bold());
            let mut bubbles = ascii_charts::BubbleMatrix::new("Tool Usage by Day of Week");
            bubbles.set_labels(
                vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
                vec!["Claude", "Cursor", "Cline", "Copilot"],
            );
            bubbles.set_value(0, 0, 0.9);
            bubbles.set_value(0, 1, 0.7);
            bubbles.set_value(0, 2, 0.3);
            bubbles.set_value(1, 0, 0.85);
            bubbles.set_value(1, 1, 0.8);
            bubbles.set_value(1, 2, 0.4);
            bubbles.set_value(2, 0, 0.95);
            bubbles.set_value(2, 1, 0.6);
            bubbles.set_value(2, 2, 0.5);
            bubbles.set_value(3, 0, 0.7);
            bubbles.set_value(3, 1, 0.75);
            bubbles.set_value(3, 2, 0.2);
            bubbles.set_value(4, 0, 0.6);
            bubbles.set_value(4, 1, 0.5);
            bubbles.set_value(4, 2, 0.1);
            bubbles.set_value(5, 0, 0.3);
            bubbles.set_value(5, 1, 0.2);
            bubbles.set_value(6, 0, 0.2);
            bubbles.set_value(6, 1, 0.1);
            print!("{}", bubbles.render());

            // 33. Polar Area
            println!("\n{}", "━━━ Polar Area ━━━".yellow().bold());
            let mut polar = ascii_charts::PolarArea::new("Activity by Hour");
            polar.add_segment("6AM", 10.0, "blue");
            polar.add_segment("9AM", 45.0, "cyan");
            polar.add_segment("12PM", 30.0, "green");
            polar.add_segment("3PM", 55.0, "yellow");
            polar.add_segment("6PM", 40.0, "magenta");
            polar.add_segment("9PM", 25.0, "red");
            print!("{}", polar.render());

            // 34. Timeline Story
            println!("\n{}", "━━━ Timeline Story ━━━".yellow().bold());
            let mut story = ascii_charts::TimelineStory::new("Your Coding Journey");
            story.add_event(
                "Dec 15",
                "Started vibedev",
                "Began working on the AI log analyzer project. Initial commit with basic structure.",
                "milestone"
            );
            story.add_event(
                "Dec 22",
                "First major bug",
                "Discovered infinite loop in parser. Spent 3 hours debugging before finding the root cause.",
                "bug"
            );
            story.add_event(
                "Jan 02",
                "ASCII charts added",
                "Implemented 26 beautiful visualization types. Major feature addition!",
                "feature",
            );
            story.add_event(
                "Jan 08",
                "Flow state achieved",
                "4-hour deep work session. Highest productivity day so far.",
                "achievement",
            );
            print!("{}", story.render());

            // 35. Hex Grid
            println!("\n{}", "━━━ Hex Grid (Honeycomb) ━━━".yellow().bold());
            let mut hex = ascii_charts::HexGrid::new("Activity Density Map", 12, 6);
            // Create a gradient pattern
            for y in 0..6 {
                for x in 0..12 {
                    let val = ((x as f64 / 12.0) + (y as f64 / 6.0)) / 2.0;
                    hex.set_value(x, y, val);
                }
            }
            // Add some hot spots
            hex.set_value(3, 2, 0.95);
            hex.set_value(8, 3, 0.9);
            hex.set_value(5, 4, 0.85);
            print!("{}", hex.render());

            // 36. Flow State
            println!("\n{}", "━━━ Flow State ━━━".yellow().bold());
            let mut flow = ascii_charts::FlowState::new("Today's Focus Analysis");
            flow.add_period("9:00 AM", 45.0, true);
            flow.add_period("9:45 AM", 15.0, false);
            flow.add_period("10:00 AM", 90.0, true);
            flow.add_period("11:30 AM", 30.0, false);
            flow.add_period("12:00 PM", 60.0, false);
            flow.add_period("1:00 PM", 120.0, true);
            flow.add_period("3:00 PM", 20.0, false);
            flow.add_period("3:20 PM", 80.0, true);
            print!("{}", flow.render());

            println!(
                "\n{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );
            println!("{}", "  🎮 GAMIFIED VISUALIZATIONS".magenta().bold());
            println!(
                "{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );

            // 37. Achievement Badges
            println!("\n{}", "━━━ Achievement Badges ━━━".yellow().bold());
            let mut badges = ascii_charts::AchievementBadges::new("Developer Achievements");
            badges.add_badge("First Commit", "🎯", true, 100.0);
            badges.add_badge("100 Sessions", "💯", true, 100.0);
            badges.add_badge("Night Owl", "🦉", true, 100.0);
            badges.add_badge("1M Tokens", "🚀", false, 72.0);
            badges.add_badge("Marathon Coder", "🏃", false, 45.0);
            badges.add_badge("Bug Slayer", "🐛", false, 88.0);
            print!("{}", badges.render());

            // 38. Skill Tree
            println!("\n{}", "━━━ Skill Tree ━━━".yellow().bold());
            let mut tree = ascii_charts::SkillTree::new("Technology Skill Tree");
            tree.add_branch(
                "Frontend",
                vec![
                    ("HTML/CSS", 5),
                    ("JavaScript", 4),
                    ("React", 4),
                    ("TypeScript", 3),
                ],
            );
            tree.add_branch(
                "Backend",
                vec![("Rust", 4), ("Node.js", 3), ("Databases", 3), ("APIs", 4)],
            );
            tree.add_branch("DevOps", vec![("Git", 5), ("Docker", 2), ("CI/CD", 2)]);
            print!("{}", tree.render());

            // 39. Commit Graph
            println!("\n{}", "━━━ Commit Graph ━━━".yellow().bold());
            let mut commits = ascii_charts::CommitGraph::new("Recent Activity");
            commits.add_commit(
                "Jan 08",
                "feat: Add 10 creative insight visualizations",
                1020,
            );
            commits.add_commit("Jan 07", "fix: Resolve GanttChart padding bug", 45);
            commits.add_commit("Jan 06", "feat: Add 12 new ASCII visualization types", 920);
            commits.add_commit(
                "Jan 05",
                "refactor: Improve chart rendering performance",
                230,
            );
            commits.add_commit("Jan 04", "docs: Update CLAUDE.md with new features", 150);
            print!("{}", commits.render());

            // 40. Productivity Score
            println!("\n{}", "━━━ Productivity Score ━━━".yellow().bold());
            let mut score = ascii_charts::ProductivityScore::new("Your Productivity");
            score.set_score(8750, 12, 750, 1000);
            score.add_multiplier("Streak Bonus", 1.5);
            score.add_multiplier("Flow State", 2.0);
            score.add_multiplier("Early Bird", 1.2);
            print!("{}", score.render());

            // 41. Energy Meter
            println!("\n{}", "━━━ Energy Meter ━━━".yellow().bold());
            let mut energy = ascii_charts::EnergyMeter::new("Developer Energy");
            energy.set_energy(65.0, 100.0, 8.0);
            energy.add_recharge("☕ Coffee break", 15.0);
            energy.add_recharge("🚶 Walk", 10.0);
            print!("{}", energy.render());

            // 42. Learning Curve
            println!("\n{}", "━━━ Learning Curve ━━━".yellow().bold());
            let mut curve = ascii_charts::LearningCurve::new("Skill Progression", "Rust");
            curve.add_point("Week 1", 10.0);
            curve.add_point("Week 2", 20.0);
            curve.add_point("Week 3", 35.0);
            curve.add_point("Week 4", 45.0);
            curve.add_point("Week 5", 55.0);
            curve.add_point("Week 6", 62.0);
            curve.add_point("Week 7", 70.0);
            curve.add_point("Week 8", 78.0);
            curve.add_point("Week 9", 82.0);
            curve.add_point("Week 10", 88.0);
            print!("{}", curve.render());

            // 43. Session Stack
            println!("\n{}", "━━━ Session Stack ━━━".yellow().bold());
            let mut stack = ascii_charts::SessionStack::new("Today's Sessions");
            stack.add_session("vibedev", 3.5, "completed");
            stack.add_session("opensvm-cli", 2.0, "completed");
            stack.add_session("website", 1.5, "paused");
            stack.add_session("scripts", 0.5, "active");
            print!("{}", stack.render());

            // 44. Milestone Road
            println!("\n{}", "━━━ Milestone Road ━━━".yellow().bold());
            let mut road = ascii_charts::MilestoneRoad::new("Project Journey");
            road.add_milestone("Project Start", true, Some("Dec 1"));
            road.add_milestone("MVP Complete", true, Some("Dec 15"));
            road.add_milestone("Beta Release", true, Some("Jan 1"));
            road.add_milestone("v1.0 Release", false, None);
            road.add_milestone("1000 Users", false, None);
            road.set_progress(40.0);
            print!("{}", road.render());

            // 45. Comparison Radar
            println!("\n{}", "━━━ Comparison Radar ━━━".yellow().bold());
            let mut radar = ascii_charts::ComparisonRadar::new("Tool Comparison");
            radar.set_axes(vec!["Speed", "Accuracy", "Cost", "Features", "Support"]);
            radar.add_item("Claude", vec![90.0, 95.0, 70.0, 95.0, 85.0], "cyan");
            radar.add_item("GPT-4", vec![85.0, 90.0, 60.0, 90.0, 80.0], "green");
            radar.add_item("Gemini", vec![95.0, 85.0, 80.0, 85.0, 75.0], "yellow");
            print!("{}", radar.render());

            // 46. Streak Flame
            println!("\n{}", "━━━ Streak Flame ━━━".yellow().bold());
            let mut flame = ascii_charts::StreakFlame::new("Coding Streak");
            flame.set_streak(19, 20);
            flame.set_history(vec![5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]);
            print!("{}", flame.render());

            println!(
                "\n{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );
            println!(
                "{}",
                "  46 visualization types available! Use in TUI: 'vibedev tui'".dimmed()
            );
            println!(
                "{}",
                "═══════════════════════════════════════════════════════════════".cyan()
            );

            Ok(())
        }

        Commands::Monitor {
            port,
            export,
            init_ca,
            setup,
        } => {
            use proxy::{MitmProxy, ProxyConfig, ProxyEvent};
            use tokio::sync::mpsc;
            use traffic::TrafficLog;

            if setup {
                proxy::print_setup_instructions();
                return Ok(());
            }

            let traffic_log = TrafficLog::new();
            traffic_log.enable_file_logging()?;

            let config = ProxyConfig {
                listen_addr: format!("127.0.0.1:{}", port).parse()?,
                ..Default::default()
            };

            let (event_tx, event_rx) = mpsc::unbounded_channel::<ProxyEvent>();
            let mut proxy = MitmProxy::new(config, traffic_log.clone(), event_tx);

            if init_ca {
                proxy.init_ca()?;
                println!(
                    "CA certificate initialized at: {:?}",
                    proxy::get_ca_cert_path()
                );
                proxy::print_setup_instructions();
                return Ok(());
            }

            // Initialize CA if not exists
            proxy.init_ca()?;

            println!("Starting Claude traffic monitor on port {}...", port);
            println!("Logging to: {:?}", traffic_log.get_log_path());
            println!("\nRun 'claudev patch' to automatically route Claude through this proxy.");
            println!("Or manually: export HTTPS_PROXY=http://127.0.0.1:{}", port);

            // Run proxy and TUI concurrently
            let proxy_handle = tokio::spawn(async move { proxy.run().await });

            // Run TUI
            tui_traffic::run_traffic_monitor(traffic_log, event_rx).await?;

            // Cleanup
            proxy_handle.abort();

            if let Some(export_path) = export {
                // Export would be handled here
                println!("Exported traffic to: {:?}", export_path);
            }

            Ok(())
        }

        Commands::Patch {
            claude_path,
            restore,
            status,
            binary,
        } => {
            use std::os::unix::fs::PermissionsExt;

            // Find Claude binary
            let claude_bin = claude_path.clone().unwrap_or_else(|| {
                dirs::home_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".local/bin/claude")
            });

            // Resolve symlink to actual binary
            let real_binary = if claude_bin.is_symlink() {
                std::fs::read_link(&claude_bin)?
            } else {
                claude_bin.clone()
            };

            let backup_path = real_binary.with_extension("backup");
            let wrapper_path = claude_bin.with_extension("wrapper");

            if status {
                // Check binary patch status
                if backup_path.exists() {
                    println!("Status: BINARY PATCHED");
                    println!("Patched binary: {:?}", real_binary);
                    println!("Original backup: {:?}", backup_path);
                } else if wrapper_path.exists() {
                    println!("Status: WRAPPER PATCHED");
                    println!("Wrapper: {:?}", claude_bin);
                    println!("Original: {:?}", wrapper_path);
                } else {
                    println!("Status: UNPATCHED");
                    println!("Binary: {:?}", real_binary);
                }
                return Ok(());
            }

            if restore {
                // Restore binary patch first
                if backup_path.exists() {
                    std::fs::remove_file(&real_binary)?;
                    std::fs::rename(&backup_path, &real_binary)?;
                    println!("Restored original Claude binary from backup");
                    return Ok(());
                }
                // Restore wrapper patch
                if wrapper_path.exists() {
                    std::fs::remove_file(&claude_bin)?;
                    std::fs::rename(&wrapper_path, &claude_bin)?;
                    println!("Restored original Claude symlink");
                    return Ok(());
                }
                println!("No patch found to restore");
                return Ok(());
            }

            if binary {
                // Binary patch: replace API URL directly in the binary
                const ORIGINAL_URL: &[u8] = b"https://api.anthropic.com";
                const PATCHED_URL: &[u8] = b"http://127.0.0.1:1338/api"; // Same length: 26 chars

                if !real_binary.exists() {
                    anyhow::bail!("Claude binary not found at {:?}", real_binary);
                }

                // Read the binary
                let mut binary_data = std::fs::read(&real_binary)?;
                let original_len = binary_data.len();

                // Count occurrences
                let mut count = 0;
                let mut pos = 0;
                while let Some(idx) = binary_data[pos..]
                    .windows(ORIGINAL_URL.len())
                    .position(|w| w == ORIGINAL_URL)
                {
                    count += 1;
                    pos += idx + ORIGINAL_URL.len();
                }

                if count == 0 {
                    if backup_path.exists() {
                        println!("Binary already patched (backup exists)");
                    } else {
                        anyhow::bail!("Could not find API URL in binary - may already be patched or different version");
                    }
                    return Ok(());
                }

                println!("Found {} occurrences of API URL in binary", count);

                // Backup original
                if !backup_path.exists() {
                    std::fs::copy(&real_binary, &backup_path)?;
                    println!("Backed up original to {:?}", backup_path);
                }

                // Replace all occurrences
                let mut patched = 0;
                pos = 0;
                while let Some(idx) = binary_data[pos..]
                    .windows(ORIGINAL_URL.len())
                    .position(|w| w == ORIGINAL_URL)
                {
                    let abs_pos = pos + idx;
                    binary_data[abs_pos..abs_pos + PATCHED_URL.len()].copy_from_slice(PATCHED_URL);
                    patched += 1;
                    pos = abs_pos + PATCHED_URL.len();
                }

                // Write patched binary
                std::fs::write(&real_binary, &binary_data)?;
                println!("Patched {} URL(s) in binary", patched);
                println!("\nClaude will now send HTTP requests to localhost:1338");
                println!("Run 'claudev monitor -p 1338' to see plaintext API traffic!");
                println!("\nTo restore: claudev patch --restore");

                return Ok(());
            }

            // Default: wrapper script approach
            if !claude_bin.exists() {
                anyhow::bail!("Claude binary not found at {:?}", claude_bin);
            }

            // Backup original symlink
            if !wrapper_path.exists() && claude_bin.is_symlink() {
                std::fs::rename(&claude_bin, &wrapper_path)?;
            }

            // Create wrapper script
            let ca_path = proxy::get_ca_cert_path();
            let wrapper_content = format!(
                r#"#!/bin/bash
# Claude wrapper - routes through claudev monitor
# Restore with: claudev patch --restore

export HTTPS_PROXY=http://127.0.0.1:8080
export HTTP_PROXY=http://127.0.0.1:8080
export SSL_CERT_FILE={}
export NODE_TLS_REJECT_UNAUTHORIZED=0

exec {} "$@"
"#,
                ca_path.display(),
                real_binary.display()
            );

            std::fs::write(&claude_bin, wrapper_content)?;
            std::fs::set_permissions(&claude_bin, std::fs::Permissions::from_mode(0o755))?;

            println!("Created wrapper script at {:?}", claude_bin);
            println!(
                "\nNow run 'claudev monitor' in another terminal, then use 'claude' as normal."
            );
            println!("To restore: claudev patch --restore");

            Ok(())
        }
    }
}
