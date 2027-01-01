//! CLI argument definitions using Clap

use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

use crate::config::OutputFormat;

#[derive(Parser)]
#[command(name = "gsheet")]
#[command(version, about = "CLI for Google Sheets management with local caching")]
#[command(propagate_version = true)]
pub struct Cli {
    /// Configuration file path
    #[arg(short, long, global = true, env = "GSHEET_CONFIG")]
    pub config: Option<PathBuf>,

    /// Spreadsheet profile to use
    #[arg(short, long, global = true, env = "GSHEET_PROFILE")]
    pub profile: Option<String>,

    /// Spreadsheet ID (overrides profile)
    #[arg(short, long, global = true, env = "GSHEET_SPREADSHEET")]
    pub spreadsheet: Option<String>,

    /// Output format (default: config `output.format`, else table)
    #[arg(
        short,
        long,
        global = true,
        default_value = "table",
        env = "GSHEET_OUTPUT"
    )]
    pub output: OutputFormat,

    /// Suppress non-essential output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Verbosity level (-v, -vv, -vvv)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Accepted for compatibility (reads always go to the API)
    #[arg(long, global = true, hide = true)]
    pub no_cache: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Clone)]
pub enum Commands {
    /// Authentication management
    Auth(AuthArgs),

    /// Sheet/tab operations
    Sheet(SheetArgs),

    /// Single cell operations
    Cell(CellArgs),

    /// Range operations
    Range(RangeArgs),

    /// Cell formatting
    Format(FormatArgs),

    /// Chart operations
    Chart(ChartArgs),

    /// Pivot table operations
    Pivot(PivotArgs),

    /// Apps Script project management
    Script(ScriptArgs),

    /// Cache management
    Cache(CacheArgs),

    /// Configuration management
    Config(ConfigArgs),

    /// Start MCP server
    Mcp(McpArgs),

    /// Generate shell completions
    Completions(CompletionsArgs),
}

// ==================
// Auth Commands
// ==================

#[derive(Args, Clone)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommands,
}

#[derive(Subcommand, Clone)]
pub enum AuthCommands {
    /// Login with OAuth 2.0 (interactive) or service account
    Login {
        /// Path to service account key JSON (uses OAuth if not provided)
        #[arg(long)]
        service_account: Option<PathBuf>,

        /// Path to OAuth client secret JSON
        #[arg(long)]
        client_secret: Option<PathBuf>,
    },

    /// Logout and clear stored credentials
    Logout,

    /// Show current authentication status
    Status,
}

// ==================
// Sheet Commands
// ==================

#[derive(Args, Clone)]
pub struct SheetArgs {
    #[command(subcommand)]
    pub command: SheetCommands,
}

#[derive(Subcommand, Clone)]
pub enum SheetCommands {
    /// List all sheets in the spreadsheet
    List,

    /// Create a new sheet
    Create {
        /// Name for the new sheet
        name: String,

        /// Insert at specific index (0-based)
        #[arg(long)]
        index: Option<i32>,
    },

    /// Delete a sheet
    Delete {
        /// Sheet name to delete
        name: String,

        /// Skip confirmation prompt (required when stdin is not a terminal)
        #[arg(long, visible_alias = "yes", short = 'y')]
        force: bool,
    },

    /// Rename a sheet
    Rename {
        /// Current sheet name
        old_name: String,

        /// New sheet name
        new_name: String,
    },

    /// Show detailed information about a sheet
    Info {
        /// Sheet name (uses first sheet if not provided)
        name: Option<String>,
    },

    /// Duplicate a sheet
    Duplicate {
        /// Source sheet name
        source: String,

        /// Name for the new copy
        new_name: String,
    },

    /// Freeze rows and/or columns
    Freeze {
        /// Sheet name
        #[arg(long)]
        sheet: String,

        /// Number of rows to freeze from the top
        #[arg(long)]
        rows: Option<i32>,

        /// Number of columns to freeze from the left
        #[arg(long)]
        columns: Option<i32>,
    },

    /// Unfreeze all rows and columns
    Unfreeze {
        /// Sheet name
        #[arg(long)]
        sheet: String,
    },

    /// Set column width
    ColumnWidth {
        /// Sheet name
        #[arg(long)]
        sheet: String,

        /// Column letter or range (e.g., "A" or "A:C")
        column: String,

        /// Width in pixels
        #[arg(long)]
        width: i32,
    },

    /// Set row height
    RowHeight {
        /// Sheet name
        #[arg(long)]
        sheet: String,

        /// Row number or range (e.g., "1" or "1:5")
        row: String,

        /// Height in pixels
        #[arg(long)]
        height: i32,
    },

    /// Auto-resize columns to fit content
    AutoResize {
        /// Sheet name
        #[arg(long)]
        sheet: String,

        /// Column range (e.g., "A:D") or "all"
        #[arg(long)]
        columns: Option<String>,

        /// Row range (e.g., "1:10") or "all"
        #[arg(long)]
        rows: Option<String>,
    },

    /// Hide rows or columns
    Hide {
        /// Sheet name
        #[arg(long)]
        sheet: String,

        /// Row range to hide (e.g., "2:5")
        #[arg(long)]
        rows: Option<String>,

        /// Column range to hide (e.g., "B:D")
        #[arg(long)]
        columns: Option<String>,
    },

    /// Show (unhide) rows or columns
    Show {
        /// Sheet name
        #[arg(long)]
        sheet: String,

        /// Row range to show (e.g., "2:5")
        #[arg(long)]
        rows: Option<String>,

        /// Column range to show (e.g., "B:D")
        #[arg(long)]
        columns: Option<String>,
    },

    /// Clear sheet contents
    Clear {
        /// Sheet name
        name: String,

        /// Clear only formatting, keep values
        #[arg(long)]
        format_only: bool,

        /// Clear only values, keep formatting
        #[arg(long)]
        values_only: bool,
    },

    /// Set sheet tab color
    TabColor {
        /// Sheet name
        name: String,

        /// Tab color (hex, e.g., #FF0000)
        #[arg(long)]
        color: String,
    },

    /// Protect a sheet
    Protect {
        /// Sheet name
        name: String,

        /// Description for the protection
        #[arg(long)]
        description: Option<String>,

        /// Warning only (allow edits but show warning)
        #[arg(long)]
        warning_only: bool,
    },

    /// Resize sheet (change row/column count)
    Resize {
        /// Sheet name
        name: String,

        /// Number of rows
        #[arg(long)]
        rows: Option<i32>,

        /// Number of columns
        #[arg(long)]
        columns: Option<i32>,
    },
}

// ==================
// Cell Commands
// ==================

#[derive(Args, Clone)]
pub struct CellArgs {
    #[command(subcommand)]
    pub command: CellCommands,
}

#[derive(Subcommand, Clone)]
pub enum CellCommands {
    /// Get a cell value
    Get {
        /// Cell reference (e.g., A1, Sheet1!B2)
        cell: String,
    },

    /// Set a cell value
    Set {
        /// Cell reference (e.g., A1, Sheet1!B2)
        cell: String,

        /// Value to set
        value: String,
    },

    /// Clear a cell
    Clear {
        /// Cell reference (e.g., A1, Sheet1!B2)
        cell: String,
    },

    /// Append a row to a sheet
    Append {
        /// Sheet name
        sheet: String,

        /// Values to append (comma-separated)
        values: Vec<String>,
    },
}

// ==================
// Range Commands
// ==================

#[derive(Args, Clone)]
pub struct RangeArgs {
    #[command(subcommand)]
    pub command: RangeCommands,
}

#[derive(Subcommand, Clone)]
pub enum RangeCommands {
    /// Get values from a range
    Get {
        /// Range in A1 notation (e.g., A1:D10, Sheet1!A1:C5)
        range: String,
    },

    /// Set values in a range
    Set {
        /// Range in A1 notation
        range: String,

        /// CSV file with values
        #[arg(long)]
        file: Option<PathBuf>,

        /// JSON array of values
        #[arg(long)]
        json: Option<String>,
    },

    /// Clear a range
    Clear {
        /// Range in A1 notation
        range: String,
    },

    /// Find cells matching a pattern
    Find {
        /// Range to search
        range: String,

        /// Regex pattern to match
        #[arg(long)]
        pattern: String,
    },
}

// ==================
// Format Commands
// ==================

#[derive(Args, Clone)]
pub struct FormatArgs {
    #[command(subcommand)]
    pub command: FormatCommands,
}

#[derive(Subcommand, Clone)]
pub enum FormatCommands {
    /// Set cell colors
    Color {
        /// Range in A1 notation
        range: String,

        /// Background color (hex, e.g., #FF0000)
        #[arg(long)]
        bg: Option<String>,

        /// Foreground/text color (hex)
        #[arg(long)]
        fg: Option<String>,
    },

    /// Set bold formatting
    Bold {
        /// Range in A1 notation
        range: String,

        /// Remove bold (default: add bold)
        #[arg(long)]
        off: bool,
    },

    /// Set italic formatting
    Italic {
        /// Range in A1 notation
        range: String,

        /// Remove italic (default: add italic)
        #[arg(long)]
        off: bool,
    },

    /// Set underline formatting
    Underline {
        /// Range in A1 notation
        range: String,

        /// Remove underline (default: add underline)
        #[arg(long)]
        off: bool,
    },

    /// Set strikethrough formatting
    Strikethrough {
        /// Range in A1 notation
        range: String,

        /// Remove strikethrough (default: add strikethrough)
        #[arg(long)]
        off: bool,
    },

    /// Set font properties
    Font {
        /// Range in A1 notation
        range: String,

        /// Font family name
        #[arg(long)]
        family: Option<String>,

        /// Font size
        #[arg(long)]
        size: Option<i32>,
    },

    /// Set text alignment
    Align {
        /// Range in A1 notation
        range: String,

        /// Horizontal alignment (left, center, right)
        #[arg(long)]
        horizontal: Option<String>,

        /// Vertical alignment (top, middle, bottom)
        #[arg(long)]
        vertical: Option<String>,
    },

    /// Set text wrapping
    Wrap {
        /// Range in A1 notation
        range: String,

        /// Wrap strategy (overflow, clip, wrap)
        #[arg(long, default_value = "wrap")]
        strategy: String,
    },

    /// Set number format
    Number {
        /// Range in A1 notation
        range: String,

        /// Number format pattern (e.g., #,##0.00)
        #[arg(long)]
        pattern: String,
    },

    /// Set cell borders
    Border {
        /// Range in A1 notation
        range: String,

        /// Border style (solid, dashed, dotted, double, medium, thick, none)
        #[arg(long, default_value = "solid")]
        style: String,

        /// Border color (hex, e.g., #000000)
        #[arg(long)]
        color: Option<String>,

        /// Apply to all borders (default)
        #[arg(long)]
        all: bool,

        /// Apply only to outer borders
        #[arg(long)]
        outer: bool,

        /// Apply to top border only
        #[arg(long)]
        top: bool,

        /// Apply to bottom border only
        #[arg(long)]
        bottom: bool,

        /// Apply to left border only
        #[arg(long)]
        left: bool,

        /// Apply to right border only
        #[arg(long)]
        right: bool,
    },

    /// Merge cells
    Merge {
        /// Range in A1 notation
        range: String,

        /// Merge type (all, rows, columns)
        #[arg(long, default_value = "all")]
        merge_type: String,
    },

    /// Unmerge cells
    Unmerge {
        /// Range in A1 notation
        range: String,
    },
}

// ==================
// Chart Commands
// ==================

#[derive(Args, Clone)]
pub struct ChartArgs {
    #[command(subcommand)]
    pub command: ChartCommands,
}

#[derive(Subcommand, Clone)]
pub enum ChartCommands {
    /// List all charts
    List,

    /// Get a specific chart
    Get {
        /// Chart ID
        id: i32,
    },

    /// Create a new chart
    Create {
        /// Chart type (line, bar, column, pie, area, scatter, combo, bubble, candlestick, histogram, treemap, scorecard, waterfall, org)
        #[arg(long, short = 't')]
        chart_type: String,

        /// Data range in A1 notation
        #[arg(long)]
        data: String,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Chart subtitle
        #[arg(long)]
        subtitle: Option<String>,

        /// Sheet name to place the chart
        #[arg(long)]
        sheet: Option<String>,

        /// Legend position (bottom, left, right, top, none)
        #[arg(long)]
        legend: Option<String>,

        /// Create stacked chart
        #[arg(long)]
        stacked: bool,

        /// Create 3D chart
        #[arg(long, name = "3d")]
        three_d: bool,

        /// Background color (hex, e.g., #FFFFFF)
        #[arg(long)]
        background_color: Option<String>,

        /// Load chart config from JSON file
        #[arg(long)]
        from_json: Option<std::path::PathBuf>,
    },

    /// Update a chart
    Update {
        /// Chart ID
        id: i32,

        /// New chart title
        #[arg(long)]
        title: Option<String>,

        /// Load updates from JSON file
        #[arg(long)]
        from_json: Option<std::path::PathBuf>,
    },

    /// Move and resize a chart
    Move {
        /// Chart ID
        id: i32,

        /// Target row
        #[arg(long)]
        row: i32,

        /// Target column
        #[arg(long)]
        col: i32,

        /// Width in pixels
        #[arg(long)]
        width: Option<i32>,

        /// Height in pixels
        #[arg(long)]
        height: Option<i32>,

        /// Target sheet name (uses current if omitted)
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Delete a chart
    Delete {
        /// Chart ID
        id: i32,
    },

    /// Create a bubble chart
    Bubble {
        /// X-axis data range
        #[arg(long)]
        x_data: String,

        /// Y-axis data range
        #[arg(long)]
        y_data: String,

        /// Bubble sizes data range
        #[arg(long)]
        sizes: Option<String>,

        /// Series/labels data range
        #[arg(long)]
        series: Option<String>,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Create a candlestick chart
    Candlestick {
        /// Data range (should contain open, high, low, close columns)
        #[arg(long)]
        data: String,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Create a scorecard chart
    Scorecard {
        /// Key value data range
        #[arg(long)]
        value: String,

        /// Baseline value data range
        #[arg(long)]
        baseline: Option<String>,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Create a histogram chart
    Histogram {
        /// Data range
        #[arg(long)]
        data: String,

        /// Bucket size
        #[arg(long)]
        bucket_size: Option<f64>,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Create a treemap chart
    Treemap {
        /// Labels data range
        #[arg(long)]
        labels: String,

        /// Sizes data range
        #[arg(long)]
        sizes: String,

        /// Parent labels data range
        #[arg(long)]
        parents: Option<String>,

        /// Colors data range
        #[arg(long)]
        colors: Option<String>,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Create a waterfall chart
    Waterfall {
        /// Data range
        #[arg(long)]
        data: String,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },

    /// Create an org chart
    Org {
        /// Labels data range
        #[arg(long)]
        labels: String,

        /// Parent labels data range
        #[arg(long)]
        parents: Option<String>,

        /// Tooltips data range
        #[arg(long)]
        tooltips: Option<String>,

        /// Chart title
        #[arg(long)]
        title: Option<String>,

        /// Sheet name
        #[arg(long)]
        sheet: Option<String>,
    },
}

// ==================
// Pivot Commands
// ==================

#[derive(Args, Clone)]
pub struct PivotArgs {
    #[command(subcommand)]
    pub command: PivotCommands,
}

#[derive(Subcommand, Clone)]
pub enum PivotCommands {
    /// List all pivot tables
    List,

    /// Get a specific pivot table
    Get {
        /// Pivot table location (sheet name or cell reference, e.g., "PivotSheet!A1")
        location: String,
    },

    /// Create a new pivot table
    Create {
        /// Source data range (e.g., "Sheet1!A1:E100")
        #[arg(long)]
        source: String,

        /// Anchor cell where pivot table will be placed (e.g., "PivotSheet!A1")
        #[arg(long)]
        anchor: String,

        /// Row grouping column offsets (comma-separated, e.g., "0,1")
        #[arg(long)]
        rows: Option<String>,

        /// Column grouping column offsets (comma-separated, e.g., "2")
        #[arg(long)]
        columns: Option<String>,

        /// Value specifications (format: "col:FUNC,col:FUNC", e.g., "2:SUM,3:AVERAGE")
        #[arg(long)]
        values: String,

        /// Filter specifications (format: "col:val1,val2;col2:val3", e.g., "4:Active,Pending")
        #[arg(long)]
        filters: Option<String>,

        /// Load config from JSON file
        #[arg(long)]
        from_json: Option<std::path::PathBuf>,
    },

    /// Update a pivot table
    Update {
        /// Pivot table location (e.g., "PivotSheet!A1")
        location: String,

        /// New row grouping column offsets
        #[arg(long)]
        rows: Option<String>,

        /// New column grouping column offsets
        #[arg(long)]
        columns: Option<String>,

        /// New value specifications
        #[arg(long)]
        values: Option<String>,

        /// Load updates from JSON file
        #[arg(long)]
        from_json: Option<std::path::PathBuf>,
    },

    /// Delete a pivot table
    Delete {
        /// Pivot table location (e.g., "PivotSheet!A1")
        location: String,
    },

    /// Refresh a pivot table's data
    Refresh {
        /// Pivot table location (e.g., "PivotSheet!A1")
        location: String,
    },
}

// ==================
// Script Commands (Apps Script)
// ==================

#[derive(Args, Clone)]
pub struct ScriptArgs {
    #[command(subcommand)]
    pub command: ScriptCommands,
}

#[derive(Subcommand, Clone)]
pub enum ScriptCommands {
    /// Run an Apps Script function
    Run {
        /// Script ID (or bound spreadsheet ID)
        script_id: String,

        /// Function name to execute
        function: String,

        /// Arguments as JSON array
        #[arg(long)]
        args: Option<String>,

        /// Execute in development mode (HEAD version)
        #[arg(long)]
        dev_mode: bool,
    },

    /// Create a new Apps Script project
    Create {
        /// Project title
        #[arg(long)]
        title: String,

        /// Parent spreadsheet ID to bind to (optional, creates standalone if omitted)
        #[arg(long)]
        parent_id: Option<String>,
    },

    /// Get project metadata
    Get {
        /// Script ID
        script_id: String,
    },

    /// Get project source files
    Content {
        /// Script ID
        script_id: String,

        /// Specific version number (default: HEAD)
        #[arg(long)]
        version: Option<i32>,
    },

    /// Push source files to project
    Push {
        /// Script ID
        script_id: String,

        /// JSON file containing script files
        #[arg(long)]
        file: std::path::PathBuf,
    },

    /// List functions in a script project
    Functions {
        /// Script ID
        script_id: String,
    },

    /// Version management
    #[command(subcommand)]
    Version(VersionCommands),

    /// Deployment management
    #[command(subcommand)]
    Deploy(DeployCommands),

    /// Get script execution metrics
    Metrics {
        /// Script ID
        script_id: String,
    },

    /// List script execution processes
    Processes {
        /// Script ID (optional, lists all user processes if omitted)
        #[arg(long)]
        script_id: Option<String>,
    },
}

#[derive(Subcommand, Clone)]
pub enum VersionCommands {
    /// Create a new version
    Create {
        /// Script ID
        script_id: String,

        /// Version description
        #[arg(long)]
        description: Option<String>,
    },

    /// List all versions
    List {
        /// Script ID
        script_id: String,
    },

    /// Get a specific version
    Get {
        /// Script ID
        script_id: String,

        /// Version number
        version: i32,
    },
}

#[derive(Subcommand, Clone)]
pub enum DeployCommands {
    /// Create a new deployment
    Create {
        /// Script ID
        script_id: String,

        /// Version number to deploy
        #[arg(long)]
        version: i32,

        /// Deployment description
        #[arg(long)]
        description: Option<String>,
    },

    /// List all deployments
    List {
        /// Script ID
        script_id: String,
    },

    /// Get a specific deployment
    Get {
        /// Script ID
        script_id: String,

        /// Deployment ID
        deployment_id: String,
    },

    /// Update a deployment to a new version
    Update {
        /// Script ID
        script_id: String,

        /// Deployment ID
        deployment_id: String,

        /// New version number
        #[arg(long)]
        version: i32,

        /// Updated description
        #[arg(long)]
        description: Option<String>,
    },

    /// Delete a deployment
    Delete {
        /// Script ID
        script_id: String,

        /// Deployment ID
        deployment_id: String,
    },
}

// ==================
// Cache Commands
// ==================

#[derive(Args, Clone)]
pub struct CacheArgs {
    #[command(subcommand)]
    pub command: CacheCommands,
}

#[derive(Subcommand, Clone)]
pub enum CacheCommands {
    /// Show cache status and statistics
    Status,

    /// Sync cache with remote (push local changes, then pull)
    Sync {
        /// Spreadsheet ID (uses current if not provided)
        spreadsheet: Option<String>,
    },

    /// Pull data from remote to cache
    Pull {
        /// Spreadsheet ID (uses current if not provided)
        spreadsheet: Option<String>,
    },

    /// Push local changes to remote
    Push {
        /// Spreadsheet ID (uses current if not provided)
        spreadsheet: Option<String>,
    },

    /// Invalidate/clear cache
    Invalidate {
        /// Spreadsheet ID (clears all if not provided)
        spreadsheet: Option<String>,
    },

    /// Clear all cached data
    Clear,
}

// ==================
// Config Commands
// ==================

#[derive(Args, Clone)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub command: ConfigCommands,
}

#[derive(Subcommand, Clone)]
pub enum ConfigCommands {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key (e.g., auth.method, cache.ttl_seconds)
        key: String,

        /// Value to set
        value: String,
    },

    /// Manage spreadsheet profiles
    Profile(ProfileArgs),
}

#[derive(Args, Clone)]
pub struct ProfileArgs {
    #[command(subcommand)]
    pub command: ProfileCommands,
}

#[derive(Subcommand, Clone)]
pub enum ProfileCommands {
    /// Add a new spreadsheet profile
    Add {
        /// Profile name
        name: String,

        /// Spreadsheet ID
        #[arg(long)]
        spreadsheet: String,

        /// Human-readable description
        #[arg(long)]
        description: Option<String>,
    },

    /// Remove a profile
    Remove {
        /// Profile name
        name: String,
    },

    /// List all profiles
    List,
}

// ==================
// MCP Commands
// ==================

#[derive(Args, Clone)]
pub struct McpArgs {
    /// Transport method
    #[arg(long, default_value = "stdio")]
    pub transport: String,

    /// Port for HTTP transport
    #[arg(long, default_value = "8080")]
    pub port: u16,
}

// ==================
// Completions Commands
// ==================

#[derive(Args, Clone)]
pub struct CompletionsArgs {
    /// Shell to generate completions for
    #[arg(value_enum)]
    pub shell: Shell,
}

#[derive(Clone, Copy, ValueEnum)]
#[allow(clippy::enum_variant_names)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    PowerShell,
}
