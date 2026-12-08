//! Plot gallery previews (not a plotting engine).
use crate::types::PlotTile;

pub const PLOT_CATEGORY_LABELS: [&str; 13] = [
    "Recently Used", "Basic 2D", "Bar, Pie, Area",
    "Multi-Panel, Multi-Axis", "Multi-Column Browser", "Statistical",
    "Contour, Heatmap", "Map", "Specialized", "Categorical",
    "3D", "Function Plot", "Extended Templates",
];

// Rows separated by newlines; semicolons separate adjacent tiles.
// Labels transcribed from screenshots supplied by the user.
pub fn plot_tiles_for(category: i32) -> Vec<PlotTile> {
    const ROWS: [&str; 13] = [
r#"Line"#,
r#"Scatter;Scatter Central;Column Scatter;Y Error;X Y Error;Error Band;Scatter + Rug;Bubble;Color Mapped;Bubble + Color Mapped
Line;Horizontal Step;Vertical Step;Spline;Line + Symbol;Line Series;Before - After;2 Point Segment;3 Point Segment;Spline Connected
Lollipop Plot;Vertical Drop Line;Density Dots;Color Dots;Colormapped Line Series;Stacked Lines by Y Offsets;Row-wise..."#,
r#"Column;Column + Label;Bar;Stacked Column;Stacked Bar;100% Stacked Column;100% Stacked Bar;Floating Column;Floating Bar;Spiral Bar Chart
3D Pie;2D Pie;Doughnut;Pie of Pie;Bar of Pie;Doughnut of Pie;100 Total Wedges Doughnut;Variable Radius Pie;Variable Radius Doughnut;Kite Diagram
Area;Stacked Area;100% Stacked Area;Fill Area;Fill 2 Colors;Bullet Chart...;Vertical Bullet Chart...;Normalized Bullet Chart...
Frequency Chart..."#,
r#"Double-Y;Double-Y Column;Double-Y Column - Line
2Ys Y-Y;2Ys Column;2Ys Column - Line Symbol;3Ys Y-YY;3Ys Y-Y-Y;4Ys Y-YYY;4Ys YY-YY;Multiple Y Axes...
Double X - Independent XY;Double X - Custom Formula;Double X - Shared Y;Arrhenius
Vertical 2 Panels;Horizontal 2 Panels;4 Panels;9 Panels;Stacked Panels...;Multiple Panels...
Zoom"#,
r#"Black Lines Browser;Color Lines Browser;Histogram Browser;Stacked Lines Browser;Stacked Panels Browser..."#,
r#"Box Chart;Interval Plot;Bar Chart;Box Overlap;Box Normal;Half Box;Bar Overlap;Bar Normal;Scatter Interval;2Ys Box
Histogram;Histogram + Rug;Histogram + Probability...;Multi-Panel Histogram;Distribution;Distribution + Rug;Histogram with Labels;Stacked Histograms;Population Pyramid;Marginal Histograms
Violin Plot;Violin with Box;Violin with Point;Violin with Quartile;Violin with Stick;Split Violin;Half Violin;Ridgeline Chart;Beeswarm Plot;Marginal Box Charts
Scatter Matrix...;Correlation Plot...;Paired Comparison Plot...;Dot Plot;Stacked Dot Plots;Bridge Chart;Stacked Bridge Chart;Stacked Total Bridge Chart;Horizontal Bridge Chart;Grouped Marginal Plot...
Pareto Chart - Binned Data...;Pareto Chart - Raw Data...;Cause and Effect Diagram...;QC (X-bar R) Chart;Control Charts...;Multi-Vari Chart...;Variability Chart...;Symmetry Plot;Run Chart
Probability Plot...;Q-Q Plot...;CDF Plot;Interaction Plot...;Main Effects Plot;Bland - Altman..."#,
r#"Contour - Color Fill;Contour - B/W Lines + Labels;Gray Scale Map;Contour - Categorical Z;Overlaid Contour Plot...;Contour Profiles;Image Profiles
Heatmap...;Heatmap with Labels...;Heatmap with Dendrogram...;Split Heatmap...;Heatmap with Split Tiles...
Polar Contour θ(X) r(Y);Polar Contour r(X) θ(Y);Polar HeatMap θ(X)r(Y);Ternary Contour;Ternary Overlaid Contour;2D Kernel Density..."#,
r#"Bar Map;Pie Map;Tile Grid Map...;Sankey Map;Stiff Map..."#,
r#"Vector XYAM;Vector XYXY;Ternary;Ternary Line + Symbol;Ternary Line;Ternary Vector;Right-Triangle Ternary;Piper...;Durov...;Stiff...
Radar;Radar Line Fill;Radar Line;Radar Symbol;Polar θ(X) r(Y);Polar r(X) θ(Y);Polar Line + Symbol θ,r;Polar Line + Symbol r,θ;Polar Line + Symbol θ,r;Polar Line + Symbol r,θ
Wind Rose - Binned Data;Wind Rose - Raw Data...;Stacked Radial Plot;Radial Bar Plot;Radial Stacked Bar Plot;Polar Bar θ,r;Polar Bar r,θ;Polar Vector θrAM;Polar Vector θrθr;Compass Plot
High - Low - Close;Japanese Candlestick;OHLC Bar Chart;OHLC - Volume;Stock Line;Contour + Streamline;Contour Line + Gradient;Polar Contour + Gradient;Smith Chart"#,
r#"Grouped Scatter...;Color Mapped;Bubble + Color Mapped;Grouped Columns...;Grouped Floating Bar...;Grouped Histogram...;Grouped Dot Plots...;Grouped Stacked Dot Plots...
Grouped Box Charts - Indexed;Grouped Box Charts - Raw;Grouped Column Scatter...;Grouped Interval Plot...;Grouped Mean Bar...;Grouped Violin...;Grouped Half Violin...;Grouped Half Box...
Trellis Plot...;Double Y Trellis Plot...;Cluster Plot...
Parallel Plot;Parallel Index;Parallel Sets;Parallel Set with Weight;Sankey;Alluvial;Chord Diagram;Chord Diagram with Ratio;Ribbon Chart;100% Ribbon Chart
Sunburst;Treemap;Circular Packing...;Hierarchical Edge Bundling;Network..."#,
r#"3D Scatter;3D Scatter + Z Error Bar;3D Line;3D Trajectory;3D Vector XYZ XYZ;3D Vector XYZ dXdYdZ;3D Ribbons;3D Walls;3D Stacked Walls;3D 100% Stacked Walls
3D Waterfall;Y Color Mapped 3D Waterfall;Z Color Mapped 3D Waterfall;3D Wire Frame;3D Wire Surface;3D Colormap Surface;Surface with Projection;3D Color Fill Surface;3D X Constant with Base;3D Y Constant with Base
3D Bars;3D Stacked Bars;3D 100% Stacked Bars;3D Floating Bar;XYY 3D Bars;XYY Side by Side Bars;XYY Stacked Bars;XYY 100% Stacked Bars;3D Ternary Colormap Surface;3D Tetrahedral
3D Ternary Symbol;3D Stacked Surfaces;3D Stacked Heatmaps"#,
r#"2D Plot;2D Parametric Plot;3D Plot;3D Parametric Plot"#,
r#"Triangle Heatmap (Contour,);XPS Area (Specialized);Heatmap with Significant;XRD with PDF (Specialized);Raised Relief Map (3D);Cluster Plot with Confidence;Time Series Explorer (Multi-Pane)"#
    ];
    let Ok(category)=usize::try_from(category) else {return Vec::new()};
    let Some(rows)=ROWS.get(category) else {return Vec::new()};
    rows.trim().lines().enumerate().flat_map(|(row, line)| {
        line.trim().split(';').enumerate().filter(|(_, title)| !title.trim().is_empty())
            .map(move |(col, title)| {
                // Distinct, originally drawn scientific thumbnails; these are
                // visual placeholders, not OriginLab's copyrighted icon files.
                let lower=title.to_ascii_lowercase();
                let kind=if lower.contains("pie") || lower.contains("doughnut") {3}
                    else if lower.contains("histogram") || lower.contains("bar") || lower.contains("column") {2}
                    else if lower.contains("scatter") || lower.contains("dot") || lower.contains("bubble") {1}
                    else if lower.contains("heatmap") || lower.contains("contour") {7}
                    else if lower.contains("map") {8}
                    else if lower.contains("polar") || lower.contains("radar") || lower.contains("radial") {9}
                    else if lower.contains("3d") || lower.contains("surface") {10}
                    else if lower.contains("area") || lower.contains("fill") {4}
                    else if lower.contains("box") || lower.contains("violin") {6}
                    else if lower.contains("ternary") {11}
                    else if lower.contains("sankey") || lower.contains("alluvial") {12}
                    else if lower.contains("distribution") {5}
                    else if lower.contains("vector") {13}
                    else if lower.contains("stack") {14}
                    else if lower.contains("error") || lower.contains("interval") {15}
                    else {0};
                PlotTile {
                    title: title.trim().into(),
                    col: col as i32,
                    row: row as i32,
                    icon_kind: kind,
                }
            })
    }).collect()
}

pub fn plot_content_height(category: i32) -> i32 {
    plot_tiles_for(category).iter().map(|p| p.row).max().unwrap_or(0)*106+110
}

