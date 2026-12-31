//! Small static SVG scatter chart with an Earth reference point, optional
//! shaded bands, a reference curve and one labelled point.

use leptos::prelude::*;

const CHART_X_LEFT: f64 = 68.0;
const CHART_X_RIGHT: f64 = 692.0;
const CHART_Y_TOP: f64 = 20.0;
const CHART_Y_BOTTOM: f64 = 236.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub label: &'static str,
    pub min: f64,
    pub max: f64,
    pub log: bool,
    pub ticks: &'static [f64],
    /// Appended to tick labels, e.g. "×".
    pub tick_suffix: &'static str,
}

impl Axis {
    /// Position of `value` as a 0–1 fraction of the axis, clamped.
    fn fraction(self, value: f64) -> f64 {
        let value = value.clamp(self.min, self.max);
        if self.log {
            (value.ln() - self.min.ln()) / (self.max.ln() - self.min.ln())
        } else {
            (value - self.min) / (self.max - self.min)
        }
    }

    fn x(self, value: f64) -> f64 {
        CHART_X_LEFT + (CHART_X_RIGHT - CHART_X_LEFT) * self.fraction(value)
    }

    fn y(self, value: f64) -> f64 {
        CHART_Y_BOTTOM - (CHART_Y_BOTTOM - CHART_Y_TOP) * self.fraction(value)
    }
}

/// A shaded range along one axis, with a label at its start and an
/// optional note at its far end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub from: f64,
    pub to: f64,
    pub label: &'static str,
    pub note: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScatterPoint {
    pub x: f64,
    pub y: f64,
    pub title: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Callout {
    pub x: f64,
    pub y: f64,
    pub text: String,
    /// Place the label to the left of the point instead of the right.
    pub left: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScatterChartSpec {
    pub title: &'static str,
    pub description: String,
    pub x: Axis,
    pub y: Axis,
    pub points: Vec<ScatterPoint>,
    /// Earth's position on this chart.
    pub earth: (f64, f64),
    pub earth_label: &'static str,
    /// Visible name of the reference point ("Earth", "Jupiter").
    pub earth_name: &'static str,
    /// Vertical band (an x range).
    pub x_band: Option<Band>,
    /// Horizontal band (a y range).
    pub y_band: Option<Band>,
    pub curve: Option<(Vec<(f64, f64)>, &'static str)>,
    pub callout: Option<Callout>,
}

#[component]
pub fn ScatterChart(spec: ScatterChartSpec) -> impl IntoView {
    let ScatterChartSpec {
        title,
        description,
        x,
        y,
        points,
        earth,
        earth_label,
        earth_name,
        x_band,
        y_band,
        curve,
        callout,
    } = spec;
    let earth_x = x.x(earth.0);
    let earth_y = y.y(earth.1);
    // The y-band label sits at the right edge unless an x-band box reaches it.
    let lane_note_x = x_band
        .as_ref()
        .filter(|band| x.x(band.to) > CHART_X_RIGHT - 180.0)
        .map_or(CHART_X_RIGHT - 8.0, |band| x.x(band.from) - 8.0);

    view! {
        <figure class="scatter-chart">
            <svg
                class="scatter-chart__svg"
                viewBox="0 0 720 298"
                role="img"
                aria-label=title
            >
                <title>{title}</title>
                <desc>{description}</desc>

                {y_band.map(|band| {
                    let top = y.y(band.to);
                    let bottom = y.y(band.from);
                    view! {
                        <rect
                            class="scatter-chart__zone scatter-chart__zone--earth"
                            x=CHART_X_LEFT
                            y=top
                            width=CHART_X_RIGHT - CHART_X_LEFT
                            height=bottom - top
                        />
                        // Just below the band, where points are rare.
                        <text class="scatter-chart__lane-note" x=lane_note_x y=bottom + 14.0 text-anchor="end">
                            {band.label}
                        </text>
                    }
                })}

                {x.ticks
                    .iter()
                    .map(|&tick| {
                        let position = x.x(tick);
                        view! {
                            <line class="scatter-chart__grid" x1=position y1=CHART_Y_TOP x2=position y2=CHART_Y_BOTTOM/>
                            <text class="scatter-chart__tick" x=position y="258" text-anchor="middle">
                                {format!("{}{}", format_value(tick, 3), x.tick_suffix)}
                            </text>
                        }
                    })
                    .collect_view()}

                {y.ticks
                    .iter()
                    .map(|&tick| {
                        let position = y.y(tick);
                        view! {
                            <line class="scatter-chart__grid" x1=CHART_X_LEFT y1=position x2=CHART_X_RIGHT y2=position/>
                            <text class="scatter-chart__tick" x=CHART_X_LEFT - 10.0 y=position + 4.0 text-anchor="end">
                                {format!("{}{}", format_value(tick, 3), y.tick_suffix)}
                            </text>
                        }
                    })
                    .collect_view()}

                <line class="scatter-chart__axis" x1=CHART_X_LEFT y1=CHART_Y_TOP x2=CHART_X_LEFT y2=CHART_Y_BOTTOM/>
                <line class="scatter-chart__axis" x1=CHART_X_LEFT y1=CHART_Y_BOTTOM x2=CHART_X_RIGHT y2=CHART_Y_BOTTOM/>
                <text class="scatter-chart__axis-label" x=(CHART_X_LEFT + CHART_X_RIGHT) / 2.0 y="286" text-anchor="middle">
                    {x.label}
                </text>
                <text class="scatter-chart__axis-label" transform="rotate(-90 16 128)" x="16" y="128" text-anchor="middle">
                    {y.label}
                </text>

                {x_band.map(|band| {
                    let left = x.x(band.from);
                    let width = x.x(band.to) - left;
                    view! {
                        <rect
                            class="scatter-chart__band"
                            x=left
                            y=CHART_Y_TOP
                            width=width
                            height=CHART_Y_BOTTOM - CHART_Y_TOP
                            rx="4"
                        />
                        <text class="scatter-chart__band-label" x=left + width / 2.0 y=CHART_Y_TOP + 16.0 text-anchor="middle">
                            {band.label}
                        </text>
                        {band.note.map(|note| view! {
                            <text class="scatter-chart__band-note" x=left + width / 2.0 y=CHART_Y_BOTTOM - 10.0 text-anchor="middle">
                                {note}
                            </text>
                        })}
                    }
                })}

                {curve.map(|(samples, label)| {
                    let polyline = samples
                        .iter()
                        .map(|&(cx, cy)| format!("{:.1},{:.1}", x.x(cx), y.y(cy)))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let (lx, ly) = samples.first().copied().unwrap_or((x.min, y.min));
                    view! {
                        <polyline class="scatter-chart__curve" points=polyline></polyline>
                        // Below the rising curve, clear of the line.
                        <text class="scatter-chart__lane-note" x=x.x(lx) + 150.0 y=y.y(ly) + 4.0>
                            {label}
                        </text>
                    }
                })}

                {points
                    .into_iter()
                    .map(|point| view! {
                        <circle
                            class="scatter-chart__dot scatter-chart__dot--earth"
                            cx=format!("{:.1}", x.x(point.x))
                            cy=format!("{:.1}", y.y(point.y))
                            r="5"
                        >
                            <title>{point.title}</title>
                        </circle>
                    })
                    .collect_view()}

                {callout.map(|callout| {
                    let cx = x.x(callout.x);
                    let (label_x, anchor) = if callout.left {
                        (cx - 12.0, "end")
                    } else {
                        (cx + 12.0, "start")
                    };
                    view! {
                        <text class="scatter-chart__callout-label" x=label_x y=y.y(callout.y) + 4.0 text-anchor=anchor>
                            {callout.text}
                        </text>
                    }
                })}

                <g class="scatter-chart__earth">
                    <title>{earth_label}</title>
                    <circle cx=earth_x cy=earth_y r="6"></circle>
                    <circle class="scatter-chart__earth-dot" cx=earth_x cy=earth_y r="2"></circle>
                    <text class="scatter-chart__earth-label" x=earth_x - 10.0 y=earth_y - 10.0 text-anchor="end">
                        {earth_name}
                    </text>
                </g>
            </svg>
        </figure>
    }
}

fn format_value(value: f64, precision: usize) -> String {
    let formatted = format!("{value:.precision$}");
    if formatted.contains('.') {
        formatted
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    } else {
        formatted
    }
}

#[cfg(test)]
mod tests {
    use super::{Axis, CHART_X_LEFT, CHART_X_RIGHT, CHART_Y_BOTTOM, CHART_Y_TOP};

    const LOG: Axis = Axis {
        label: "",
        min: 0.1,
        max: 10.0,
        log: true,
        ticks: &[],
        tick_suffix: "",
    };
    const LINEAR: Axis = Axis {
        label: "",
        min: 0.0,
        max: 10.0,
        log: false,
        ticks: &[],
        tick_suffix: "",
    };

    #[test]
    fn log_axis_centres_its_geometric_midpoint() {
        assert!((LOG.x(1.0) - (CHART_X_LEFT + CHART_X_RIGHT) / 2.0).abs() < 0.01);
        assert!((LOG.y(1.0) - (CHART_Y_TOP + CHART_Y_BOTTOM) / 2.0).abs() < 0.01);
    }

    #[test]
    fn axes_clamp_out_of_range_values() {
        assert_eq!(LOG.x(1e3), LOG.x(10.0));
        assert_eq!(LINEAR.y(-5.0), CHART_Y_BOTTOM);
        assert_eq!(LINEAR.y(50.0), CHART_Y_TOP);
    }
}
