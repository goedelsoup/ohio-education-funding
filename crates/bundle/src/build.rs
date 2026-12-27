//! Build the web feed from the district panel and the profile-report fixture.
//!
//! ```text
//! cargo run -p bundle > ../web/public/data/bundle.json
//! ```
//!
//! It takes [`project::panel()`] as the source of the funding model, joins the District Profile
//! Report for millage, expenditure, and demographics, computes the statewide aggregates, and
//! runs a fixed set of policies to produce [`crate::Checkpoint`]s. All the logic worth testing
//! lives in the calculator crates.
//!
//! # Why this is a module and not a `main.rs`
//!
//! It was one. `fn main` was three lines; the other 1,800 were derivation that nothing outside
//! the binary could call. So when `connect` wanted the district count for the repository index,
//! it could not ask — it counted occurrences of a field name in the committed `bundle.json`
//! instead.
//!
//! That discriminator broke twice. `"irn": ` stopped being unique when House districts arrived
//! carrying an IRN of their own, and the count went from 609 to 1,694 with nothing else changed.
//! `label` stopped when the deflator acquired one. Neither failure could announce itself: a
//! wrong count renders as a number, not as an error.
//!
//! [`build`] is an ordinary function now, and `main.rs` is the three lines it always was.
//!
//! # Where the fixtures are read
//!
//! Four district-level files this feed joins belong to `dispersion`, and this module used to
//! `include_str!` and parse all four itself: the FY2024 District Profile Report, Table SD-1, the
//! FY2025 spending-by-function file, and the Census Bureau's state-level survey. It resolved
//! three of them by header name and the profile report by bare column position — four
//! conventions for reading four files belonging to one crate, and none of them shared with the
//! tests that assert against the same rows.
//!
//! They are [`dispersion::profile`], [`dispersion::sd1`], [`dispersion::functions`] and
//! [`dispersion::census_states`] now. The model types stay, because they are the JSON contract
//! the web layer reads; what they are built *from* is the owning crate's reader. Where a reader
//! returns `None` and a model field cannot carry an absence, the substitution to zero is made at
//! the point of construction rather than inside a parse, so that it is visible. See issue #157.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::{
    AppropriationLine, AppropriationYear, BaseCostBuildUp, Biennium, BienniumLines, BienniumYear,
    Bundle, CapacityMeasures, CareerTechnical, CasinoYear, Categoricals, Checkpoint, Deflator,
    District, DistrictOutcome, Dpia, Draft, DraftProvision, EnglishLearners, FinanceYear,
    ForecastCheckpoint, FundingUnit, FundingUnitProgramme, FundingUnits, Gifted, HistoryYear,
    HouseDistrictMember, HouseDistrictShare, LocalCapacity, MealProgramYear, MillageAnalysis,
    National, NonpublicFederal, NonpublicOctober, NonpublicPlacement, NonpublicRate,
    NonpublicSchool, NonpublicSupport, NonpublicSupportLine, OutcomeStatewide, PolicyShape,
    Projection, ProjectionBias, PropertyTaxYear, RegimeCounterfactual, SeriesYear,
    SpecialEducation, SpendingByFunction, StateFinance, Statewide, TargetedAssistance, Typology,
    YearKind, CONTRACT_VERSION,
};
use dispersion::census_states::StateFinance as CensusState;
use dispersion::mr81::poverty_share_by_year;
use dispersion::ohio_panel::{equalization_by_year, revenue_mix_by_year};
use dispersion::profile::ProfileDistrict;
use dispersion::{partial_correlation, wealth_neutrality};
use edfund_core::stats::{correlation, median_interpolated};
use edfund_core::{AgencyType, FiscalYear};
use foundation::{aggregate_base_cost, StatewideFactors};
use project::appropriations::{self, Basis};
use project::drafts::Lever;
use project::finances::{finances, for_district, Finances};
use project::legislative_district::{legislative_districts, overlaps, Chamber};
use project::line_origins;
use project::outcomes::{joined, Joined};
use project::panel::categoricals::{TA_MEDIAN_WEALTH_PER_PUPIL, TA_MEDIAN_WEIGHTED_WEALTH};
use project::panel::supplements::{PREK_SPED_APPROPRIATION, PREK_SPED_PRORATION};
use project::panel::{
    panel, DistrictRecord, DPIA_BLEND, HISTORY_YEARS, MINIMUM_STATE_SHARE, MODEL_YEAR,
    TA_SUPPLEMENT_TOP_RATE,
};
use project::policy::{Backstop, GuaranteeRule, Policy};
use project::report::{enrollment_growth_prior, forecast, simulate};
use project::series::{Method, DEFAULT_DAMPING, DEFAULT_SHRINK_WEIGHT, ONE_SIGMA};
use project::session_laws;
use project::transport::MINIMUM_STATE_SHARE_FY2027 as TRANSPORT_FLOOR;
use scenario_delta::ScenarioDelta;

/// The furthest year the page will offer, ten past the last observation.
///
/// Not further: the projection is damped precisely because an undamped trend produces a
/// confident and absurd number at a long horizon, and offering FY2050 would invite one anyway.
const HORIZON: FiscalYear = FiscalYear(2036);

/// The fiscal year the District Profile Report describes. The report itself is
/// [`dispersion::profile`].
const PROFILE_YEAR: u16 = 2024;

/// The school year the report card describes, as its publisher writes it.
///
/// A constant and not a derivation, because a school year is the one reckoning with no number to
/// read off a row: the extract carries `performance_index`, not `2024-25`. It is named here, once,
/// rather than typed into an Astro `<meta>` description, which is where it lived and where
/// nothing checked it.
///
/// It is not merely a constant, though. `report_card_fixture_and_year_agree` holds it against the
/// fixture *path* — `report-card-2425-district-data.csv` — so swapping in next year's download
/// without moving the label fails the build. A named constant nothing checks is the same hazard
/// as a literal; the check is what makes the difference.
const REPORT_CARD_YEAR: &str = "2024-25";

/// The report card extract the label above describes, named so the two can be checked against
/// each other. The file itself is read by `project::outcomes`.
///
/// Test-only: it exists to be compared with [`REPORT_CARD_YEAR`], not to be read.
#[cfg(test)]
const REPORT_CARD_FIXTURE: &str = "report-card-2425-district-data.csv";

/// The fiscal year the report card's *spending* columns are on.
///
/// One year, two reckonings. The report card publishes attainment for the 2024-25 school year and
/// operating expenditure for FY2025 in the same download, and a card showing both under one label
/// would be picking one and being wrong about the other half of its own figures.
const REPORT_CARD_SPENDING_YEAR: u16 = 2025;

/// Every draft, flattened for the feed.
///
/// The unpriced provisions are exported alongside the priced ones rather than filtered out. A feed
/// carrying only the levers would let the site show a statewide total for two of a bill's five
/// clauses with nothing on the page saying so, which is the failure `project::drafts::Priced`
/// exists to make impossible one layer down.
fn draft_export() -> Vec<Draft> {
    project::drafts::drafts()
        .into_values()
        .map(|draft| Draft {
            slug: draft.slug,
            provisions: draft
                .provisions
                .into_iter()
                .map(|p| DraftProvision {
                    ordinal: p.ordinal,
                    // The key rather than the parsed variant: the query string the scenario page
                    // reads is keyed on these five strings, and `Lever::key` is where they are
                    // written down so this is not a second place they could drift from.
                    lever: p.lever.map(Lever::key).unwrap_or_default().to_string(),
                    title: p.title,
                    authority: p.authority,
                    parameter: p.parameter,
                    proposed: p.proposed,
                    note: p.note,
                })
                .collect(),
        })
        .collect()
}

/// The policies the web layer must reproduce before it may compute its own.
///
/// Chosen to exercise every lever and both sides of the guarantee's `max`: removal and a
/// partial phase-out take different paths through it, and a base cost increase moves districts
/// across the threshold in a way no purely linear scenario would.
/// Transportation's calculated amount, before any state share is applied.
///
/// The department publishes each component net of `max(the district's own share, the floor in
/// force)`, so recovering the gross is a division by that same maximum. Districts with no
/// published share or no components have nothing to recover and report zero — the browser holds
/// them at what they were paid, as `project::policy` does.
fn transport_gross(record: &project::panel::DistrictRecord) -> f64 {
    let components = record.transportation.components();
    let Some(share) = record.published_state_share.filter(|s| *s > 0.0) else {
        return 0.0;
    };
    if components <= 0.0 {
        return 0.0;
    }
    components / share.max(project::transport::MINIMUM_STATE_SHARE_FY2027)
}

/// The shapes alone, for the test that every lever is exercised by one.
///
/// Exposed rather than the whole list because a `Policy` is not comparable field by field from
/// outside this crate, and the shape is what the feed carries and the browser reads — a lever
/// that reaches `Policy` and not the shape is as invisible to the browser as one that reaches
/// neither. See `tests/every_lever_is_checkpointed.rs`.
#[must_use]
pub fn checkpoint_shapes() -> Vec<PolicyShape> {
    checkpoint_policies()
        .into_iter()
        .map(|(_, _, shape)| shape)
        .collect()
}

fn checkpoint_policies() -> Vec<(&'static str, Policy, PolicyShape)> {
    // The five original levers positionally, the three added ones by `..`: eight positional
    // arguments is where a shape helper stops being readable and starts being a place to
    // transpose two numbers.
    let shape = |guarantee, argument, base_cost_scale, minimum_state_share, base, categorical| {
        PolicyShape {
            guarantee,
            guarantee_argument: argument,
            base_cost_scale,
            minimum_state_share,
            phase_in_general: base,
            phase_in_dpia: categorical,
            dpia_directly_certified_weight: DPIA_BLEND.1,
            supplemental_top_rate: 0.0,
            transportation_floor: TRANSPORT_FLOOR,
            backstop: "as-enacted",
        }
    };
    vec![
        (
            "current law",
            Policy::current_law(),
            shape("as-enacted", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0),
        ),
        (
            "guarantee removed",
            Policy {
                guarantee: GuaranteeRule::Removed,
                ..Policy::current_law()
            },
            shape("removed", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0),
        ),
        (
            "guarantee half phased out",
            Policy {
                guarantee: GuaranteeRule::PhasedOut { remaining: 0.5 },
                ..Policy::current_law()
            },
            shape("phase-out", 0.5, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0),
        ),
        (
            "guarantee rebased to 90%",
            Policy {
                guarantee: GuaranteeRule::Rebased { factor: 0.9 },
                ..Policy::current_law()
            },
            shape("rebase", 0.9, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0),
        ),
        (
            "base cost +5%",
            Policy {
                base_cost_scale: 1.05,
                ..Policy::current_law()
            },
            shape("as-enacted", 0.0, 1.05, MINIMUM_STATE_SHARE, 1.0, 1.0),
        ),
        (
            "minimum state share 15%",
            Policy {
                minimum_state_share: 0.15,
                ..Policy::current_law()
            },
            shape("as-enacted", 0.0, 1.0, 0.15, 1.0, 1.0),
        ),
        (
            "base cost +10%, guarantee removed",
            Policy {
                base_cost_scale: 1.10,
                guarantee: GuaranteeRule::Removed,
                ..Policy::current_law()
            },
            shape("removed", 0.0, 1.10, MINIMUM_STATE_SHARE, 1.0, 1.0),
        ),
        (
            "phase-in 50% base cost, 0% categorical",
            Policy {
                phase_in_general: 0.5,
                phase_in_dpia: 0.0,
                ..Policy::current_law()
            },
            shape("as-enacted", 0.0, 1.0, MINIMUM_STATE_SHARE, 0.5, 0.0),
        ),
        // The three levers added when Stage 3 was worked. Each is here because the browser can
        // reproduce every checkpoint above it without having implemented any of them.
        (
            // Zero is the count the formula used before H.B. 96: economically disadvantaged ADM
            // alone. It exercises the statewide rescale, which is the part of this lever a
            // per-district implementation would get wrong.
            "DPIA on the disadvantaged count alone",
            Policy {
                dpia_directly_certified_weight: 0.0,
                ..Policy::current_law()
            },
            PolicyShape {
                dpia_directly_certified_weight: 0.0,
                ..shape("as-enacted", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0)
            },
        ),
        (
            // The repealed tier restored at the schedule it was last paid on, which is the only
            // checkpoint whose baseline is a programme paying nothing.
            "supplemental targeted assistance restored",
            Policy {
                supplemental_top_rate: TA_SUPPLEMENT_TOP_RATE,
                ..Policy::current_law()
            },
            PolicyShape {
                supplemental_top_rate: TA_SUPPLEMENT_TOP_RATE,
                ..shape("as-enacted", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0)
            },
        ),
        (
            // The one lever that moves no core foundation funding at all. A browser that had
            // implemented nothing would reproduce `realized_aid` here exactly and fail on cost,
            // which is the disagreement the checkpoint exists to surface.
            "transportation floor at 37.5%",
            Policy {
                transportation_floor: 0.375,
                ..Policy::current_law()
            },
            PolicyShape {
                transportation_floor: 0.375,
                ..shape("as-enacted", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0)
            },
        ),
        /*
         * The backstop's other two readings, which no checkpoint moved for as long as the lever
         * existed.
         *
         * `backstop` reached `PolicyShape` with the lever and nothing here moved it off
         * `as-enacted`, so the browser was free to compute Section 265.225 wrongly under either
         * of the other two and still report itself verified — the exact hole
         * `tests/every_lever_is_checkpointed.rs` exists to refuse, and one it could not see
         * because its own field list stopped at nine. Both are paired with a guarantee removal
         * because `[K]` is what a removal runs into: at current law the section does not move,
         * so a checkpoint holding the guarantee still would price all three readings at zero.
         */
        (
            "guarantee removed, Section 265.225 repealed alongside",
            Policy {
                guarantee: GuaranteeRule::Removed,
                backstop: Backstop::Repealed,
                ..Policy::current_law()
            },
            PolicyShape {
                backstop: "repealed",
                ..shape("removed", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0)
            },
        ),
        (
            // The third reading, and the only checkpoint whose arithmetic needs a column the
            // department does not publish: `[L1]` less the guarantee the previous formula paid,
            // joined from two further files by `project::transition_base` and carried per
            // district as `guarantee_in_fy21_base`. A browser that ignored that column would
            // reproduce the checkpoint above it and fail here.
            "guarantee removed, Section 265.225 recomputed without it",
            Policy {
                guarantee: GuaranteeRule::Removed,
                backstop: Backstop::Rebased,
                ..Policy::current_law()
            },
            PolicyShape {
                backstop: "rebased",
                ..shape("removed", 0.0, 1.0, MINIMUM_STATE_SHARE, 1.0, 1.0)
            },
        ),
    ]
}

/// The (policy, year) pairs the web layer must reproduce before it may draw a band.
///
/// Chosen so that reproducing them is not reproducible by accident. Current law and the
/// guarantee removed at the *same* year is the pair that pins the guarantee's role as a shock
/// absorber — if the page's band is right for one and wrong for the other, it has got the kink
/// in the aid curve wrong rather than the arithmetic. A short horizon checks that the interval
/// compounds with the square root of the years rather than linearly, and a long one at a moved
/// base cost checks that damping is applied per year rather than once.
fn forecast_years() -> Vec<(&'static str, usize, FiscalYear)> {
    vec![
        ("current law, FY2028", 0, FiscalYear(2028)),
        ("current law, FY2032", 0, FiscalYear(2032)),
        ("guarantee removed, FY2032", 1, FiscalYear(2032)),
        ("base cost +5%, FY2036", 4, HORIZON),
    ]
}

/// `xs` against `ys` holding `control` constant.
///
/// NaN where any of the three pairings has nothing to report — fewer than two observations, or a
/// series that does not vary. The feed's fields are plain `f64`, so an absence has to arrive as
/// NaN; which inputs have no answer is [`edfund_core::stats::correlation`]'s decision and not one
/// this module makes for itself.
fn controlling_for(xs: &[f64], ys: &[f64], control: &[f64]) -> f64 {
    let r = |a: &[f64], b: &[f64]| correlation(a, b).unwrap_or(f64::NAN);
    partial_correlation(r(xs, ys), r(xs, control), r(ys, control)).unwrap_or(f64::NAN)
}

/// A share the source publishes as 0 to 100, as the fraction this bundle publishes.
///
/// Named rather than written as `/ 100.0` at three call sites, so that the next passthrough field
/// arriving on a percentage scale has something to reach for and `share_fields_are_fractions` has
/// something to point at when it fails.
fn percent_to_fraction(v: f64) -> f64 {
    v / 100.0
}

/// Three aligned series over the districts where every one of the three is present.
fn aligned(
    records: &[Joined],
    x: impl Fn(&Joined) -> Option<f64>,
    y: impl Fn(&Joined) -> Option<f64>,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut control = Vec::new();
    for record in records {
        let (Some(a), Some(b), Some(c)) = (x(record), y(record), record.economically_disadvantaged)
        else {
            continue;
        };
        xs.push(a);
        ys.push(b);
        control.push(c);
    }
    (xs, ys, control)
}

/// Where Ohio sits among the states, from the Census survey.
///
/// # Why the property tax rank is taken over a subset and the others are not
///
/// Twelve states fund schools through a parent city or county rather than through a district that
/// levies for itself, so the survey attributes their property tax to the parent and reports the
/// district's own as zero. Ranking all fifty-one on property tax share would put Massachusetts and
/// Virginia at the bottom of a measure they are near the top of. Local revenue includes the parent
/// appropriation and is comparable either way, so that rank is over everyone and the property tax
/// rank is over the thirty-nine that report one.
fn national() -> Option<National> {
    let states: Vec<StateFinance> = dispersion::census_states::states()
        .into_iter()
        .map(|state: CensusState| StateFinance {
            fips: state.fips,
            name: state.name,
            systems: state.systems.unwrap_or(0.0) as usize,
            enrollment: state.enrollment,
            total_revenue: state.total_revenue,
            federal_revenue: state.federal_revenue,
            state_revenue: state.state_revenue,
            local_revenue: state.local_revenue,
            property_tax_revenue: state.property_tax,
            parent_government_revenue: state.parent_government,
            current_spending: state.current_spending,
        })
        .collect();

    if states.len() < 50 {
        return None;
    }

    let rank_of = |key: &dyn Fn(&StateFinance) -> f64, pool: &[&StateFinance]| -> usize {
        let ohio = pool
            .iter()
            .find(|s| s.name == "Ohio")
            .map_or(0.0, |s| key(s));
        pool.iter().filter(|s| key(s) > ohio).count() + 1
    };

    let all: Vec<&StateFinance> = states.iter().collect();
    let independent: Vec<&StateFinance> =
        states.iter().filter(|s| s.fiscally_independent()).collect();

    let total = |pick: &dyn Fn(&StateFinance) -> f64| states.iter().map(pick).sum::<f64>();
    let revenue = total(&|s| s.total_revenue);

    Some(National {
        fiscal_year: 2022,
        ohio_local_rank: rank_of(&StateFinance::local_share, &all),
        ohio_state_rank: rank_of(&StateFinance::state_share, &all),
        ohio_spending_rank: rank_of(&StateFinance::spending_per_pupil, &all),
        ohio_property_tax_rank: rank_of(
            &|s: &StateFinance| {
                if s.total_revenue > 0.0 {
                    s.property_tax_revenue / s.total_revenue
                } else {
                    0.0
                }
            },
            &independent,
        ),
        independent_states: independent.len(),
        national_local_share: total(&|s| s.local_revenue) / revenue,
        national_state_share: total(&|s| s.state_revenue) / revenue,
        national_spending_per_pupil: total(&|s| s.current_spending) * 1_000.0
            / total(&|s| s.enrollment),
        states,
    })
}

/// The statewide outcome block, or `None` if nothing joined.
///
/// Public because `crates/figures` pins nine of these figures for the corpus, and calling
/// [`build`] to reach them would rebuild every panel in the bundle to read one struct. The
/// argument is `project::outcomes::Joined`, which the manifest already holds.
#[must_use]
pub fn outcome_statewide(records: &[Joined]) -> Option<OutcomeStatewide> {
    if records.is_empty() {
        return None;
    }
    let index = |r: &Joined| r.outcome.performance_index;
    let growth = |r: &Joined| r.outcome.progress_effect_size;
    let guarantee = |r: &Joined| Some(if r.on_guarantee() { 1.0 } else { 0.0 });
    let enrolled = |r: &Joined| r.outcome.per_enrolled_pupil();
    let weighted = |r: &Joined| r.outcome.per_equivalent_pupil;

    let (poverty_series, index_series, _) =
        aligned(records, |r| r.economically_disadvantaged, index);
    let (guarantee_series, guarantee_index, guarantee_poverty) = aligned(records, guarantee, index);
    let (spend_series, growth_series, spend_poverty) = aligned(records, enrolled, growth);
    let (weighted_series, weighted_index, _) = aligned(records, weighted, index);
    let (enrolled_series, enrolled_index, _) = aligned(records, enrolled, index);

    // Federal money is allocated largely by poverty, so the raw association with attainment is
    // mostly the poverty association wearing a different label. Both are reported.
    let federal = |r: &Joined| {
        let (part, whole) = (
            r.outcome.per_equivalent_pupil_federal?,
            r.outcome.per_equivalent_pupil?,
        );
        (whole > 0.0).then_some(part / whole)
    };
    let (federal_series, federal_index, federal_poverty) = aligned(records, federal, index);
    let shares: Vec<f64> = records.iter().filter_map(federal).collect();

    // The two growth measures the department publishes for the same district and year.
    let one_year = |r: &Joined| r.outcome.progress_effect_size_one_year;
    let (three, one, _) = aligned(records, growth, one_year);

    // Published to two decimals, so a printed 0.00 is anything in (-0.005, 0.005) and has no sign.
    // Excluding those is the difference between reporting 44 and reporting 76.
    const DETERMINATE: f64 = 0.005;
    const MATERIAL: f64 = 0.05;
    let pairs: Vec<(f64, f64)> = three.iter().copied().zip(one.iter().copied()).collect();
    let determinate: Vec<(f64, f64)> = pairs
        .iter()
        .copied()
        .filter(|(a, b)| a.abs() >= DETERMINATE && b.abs() >= DETERMINATE)
        .collect();
    let disagree = determinate
        .iter()
        .filter(|(a, b)| (*a > 0.0) != (*b > 0.0))
        .count();
    let materially = determinate
        .iter()
        .filter(|(a, b)| (*a > 0.0) != (*b > 0.0) && a.abs() >= MATERIAL && b.abs() >= MATERIAL)
        .count();

    let median_index = |on: bool| {
        median_interpolated(
            records
                .iter()
                .filter(|r| r.on_guarantee() == on)
                .filter_map(index),
        )
        .unwrap_or(0.0)
    };

    Some(OutcomeStatewide {
        districts: records.len(),
        poverty_vs_performance: correlation(&poverty_series, &index_series).unwrap_or(f64::NAN),
        guarantee_vs_performance: correlation(&guarantee_series, &guarantee_index)
            .unwrap_or(f64::NAN),
        guarantee_vs_performance_controlled: controlling_for(
            &guarantee_series,
            &guarantee_index,
            &guarantee_poverty,
        ),
        spending_vs_growth_controlled: controlling_for(
            &spend_series,
            &growth_series,
            &spend_poverty,
        ),
        weighted_spending_vs_performance: correlation(&weighted_series, &weighted_index)
            .unwrap_or(f64::NAN),
        enrolled_spending_vs_performance: correlation(&enrolled_series, &enrolled_index)
            .unwrap_or(f64::NAN),
        median_performance_on_guarantee: median_index(true),
        median_performance_on_formula: median_index(false),
        median_federal_share: median_interpolated(shares.clone()).unwrap_or(0.0),
        max_federal_share: shares.iter().copied().fold(0.0, f64::max),
        federal_share_above_tenth: shares.iter().filter(|s| **s > 0.10).count(),
        federal_share_vs_performance: controlling_for(
            &federal_series,
            &federal_index,
            &federal_poverty,
        ),
        federal_share_vs_performance_raw: correlation(&federal_series, &federal_index)
            .unwrap_or(f64::NAN),
        growth_measures_disagree: disagree,
        growth_measures_determinate: determinate.len(),
        growth_measures_disagree_materially: materially,
        growth_measure_agreement: correlation(&three, &one).unwrap_or(f64::NAN),
    })
}

/// The 99 House districts, apportioned, in the bundle's own shape.
///
/// `project::legislative_district` does the arithmetic and the verification; this only restates it for
/// the feed, so that the reconciliation test lives beside the apportionment rather than here.
fn house_district_block(records: &[DistrictRecord], chamber: Chamber) -> Vec<crate::HouseDistrict> {
    legislative_districts(records, chamber)
        .into_iter()
        .map(|h| crate::HouseDistrict {
            number: h.number,
            adm: h.adm,
            realized_aid: h.realized_aid,
            base_cost_state_share: h.base_cost_state_share,
            categorical_funding: h.categorical_funding,
            guarantee: h.guarantee,
            districts_on_guarantee: h.districts_on_guarantee,
            districts_at_minimum_state_share: h.districts_at_minimum_state_share,
            districts_wholly_inside: h.districts_wholly_inside,
            members: h
                .members
                .into_iter()
                .map(|m| HouseDistrictMember {
                    irn: m.irn,
                    name: m.name,
                    share: m.share,
                    share_of_house_district: m.share_of_house_district,
                    adm: m.adm,
                    realized_aid: m.realized_aid,
                    wholly_inside: m.wholly_inside,
                })
                .collect(),
        })
        .collect()
}

/// Everything joined onto one district, named rather than positional.
///
/// Seven optional references in a row is the mistake the `Fy27Sheets` struct was introduced to
/// prevent on the connector side, arriving here from the other direction: most of these are
/// `Option<&…>` of different types, so a transposition is a compile error more often than not —
/// but `taxes` and `functions` are both `Option<&…>` over collections and would swap silently.
struct Joins<'a> {
    profile: Option<&'a ProfileDistrict>,
    outcome: Option<&'a Joined>,
    money: Option<&'a Finances>,
    taxes: Option<&'a Vec<PropertyTaxYear>>,
    functions: Option<&'a SpendingByFunction>,
    house_districts: &'a [HouseDistrictShare],
    national: Option<&'a dispersion::national_peers::NationalPosition>,
    /// Recognized valuation for every district at TY2024, keyed by IRN.
    ///
    /// Shared across the whole panel rather than looked up per district, because it is parsed once
    /// from the committed abstract and every row needs it.
    recognized: &'a HashMap<String, regime_diff::Recognition>,
    /// The casino county student fund by fiscal year, and the county funds the district was last
    /// paid out of. Absent for a district the Department of Taxation's sheets do not name.
    casino: Option<&'a (Vec<CasinoYear>, Option<usize>)>,
    /// The district's three observed years, or `None` for one the payment files do not carry.
    ///
    /// Built once for the whole panel rather than looked up per district: `biennium::at` walks
    /// three fixtures per call, which over 609 districts is 1,827 fixture parses.
    biennium: Option<&'a project::biennium::Row>,
    /// What kind of district the department says this is, or `None` for one its 2013 roster does
    /// not carry. Built once for the whole panel: the fixture is 614 rows and is read per call.
    typology: Option<&'a dispersion::typology::District>,
    /// The district's buildings on the EdChoice designated list, and how many are designated.
    ///
    /// `None` for a district the list does not carry. Built once for the whole panel, because
    /// `dispersion::designated::by_district` reads 2,877 rows per call.
    designated: Option<&'a (usize, usize)>,
    /// The chartered nonpublic schools placed in the district at the latest October. Empty for
    /// none. Built once for the whole panel: grouping walks the building panel's 38,000 rows.
    nonpublic_schools: &'a [NonpublicSchool],
    /// The district in the FY2026 model, or `None` for one it does not carry. Built once for the
    /// whole panel, like `biennium`.
    prior: Option<&'a project::prior_model::Prior>,
}

/// The biennium block, or zeroes for a district the payment files do not carry.
///
/// Zeroes rather than `Option` because every district in the committed panel is in all three
/// files — `the_biennium_a_district_was_paid_across.rs` asserts the join is 609 of 609 — so the
/// absent case is unreachable and a nullable field would be a shape the web has to handle and
/// never sees.
fn biennium_of(row: Option<&project::biennium::Row>) -> Biennium {
    use project::biennium::{BASELINE_YEAR, MIDDLE_YEAR};
    let Some(row) = row else {
        return Biennium {
            years: [BASELINE_YEAR.0, MIDDLE_YEAR.0, MODEL_YEAR.0],
            total_state_support: [0.0; 3],
            foundation_aid: [0.0; 3],
            lines: BienniumLines {
                foundation: 0.0,
                transportation: 0.0,
                special_education_transportation: 0.0,
                preschool_special_education: 0.0,
                supplements: 0.0,
            },
            observed: [BienniumYear::default(); 3],
            valuation: [0.0; 3],
            valuation_tax_years: project::biennium::VALUATION_TAX_YEARS,
        };
    };
    let years = [BASELINE_YEAR, MIDDLE_YEAR, MODEL_YEAR];
    let read =
        |change: &project::biennium::Change| years.map(|year| change.at(year).unwrap_or_default());
    Biennium {
        years: years.map(|year| year.0),
        total_state_support: read(&row.total),
        foundation_aid: read(&row.foundation),
        lines: BienniumLines {
            foundation: row.lines.foundation,
            transportation: row.lines.transportation,
            special_education_transportation: row.lines.special_education_transportation,
            preschool_special_education: row.lines.preschool_special_education,
            supplements: row.lines.supplements,
        },
        observed: row.years.map(|year| {
            let transfers = year.transfers;
            BienniumYear {
                targeted_assistance: year.supplements.targeted_assistance,
                formula_transition: year.supplements.formula_transition,
                base_funding: year.supplements.base_funding,
                enrollment_growth: year.supplements.enrollment_growth,
                performance: year.supplements.performance,
                transportation: year.paid.transportation,
                special_education_transportation: year.paid.special_education_transportation,
                preschool_special_education: year.paid.preschool_special_education,
                enrolled_adm: year.enrolled_adm,
                funding_base: year.phase_in.funding_base,
                phase_in_calculated: year.phase_in.calculated,
                phase_in_paid: year.phase_in.paid,
                state_share: year.state_share,
                transfers: transfers.map(|t| t.total),
                service_center_charge: transfers.and_then(|t| t.service_center),
                other_adjustments: transfers.and_then(|t| t.other),
                net_state_funding: transfers.map(|t| t.net_state_funding),
                dpia: year.dpia,
            }
        }),
        valuation: row.valuation,
        valuation_tax_years: project::biennium::VALUATION_TAX_YEARS,
    }
}

fn to_district(record: &DistrictRecord, joins: &Joins<'_>) -> District {
    let Joins {
        profile,
        outcome,
        money,
        taxes,
        functions,
        house_districts,
        national,
        recognized,
        casino,
        typology,
        biennium,
        designated,
        nonpublic_schools,
        prior,
    } = *joins;
    let adm = record.base_cost_adm();
    District {
        irn: record.irn.clone(),
        name: record.name.clone(),
        county: record.county.clone(),
        national: national.map(|n| crate::NationalPosition {
            local_share: n.local_share,
            local_share_percentile: n.local_share_percentile,
            revenue_per_pupil: n.revenue_per_pupil,
            revenue_per_pupil_percentile: n.revenue_per_pupil_percentile,
            spending_per_pupil: n.spending_per_pupil,
            spending_per_pupil_percentile: n.spending_per_pupil_percentile,
        }),
        transition: {
            let t = &record.transition;
            crate::Transition {
                funding_base: t.funding_base,
                open_enrollment_prior: t.open_enrollment_prior,
                open_enrollment_current: t.open_enrollment_current,
                open_enrollment_threshold: t.open_enrollment_threshold,
                open_enrollment_adjustment: t.open_enrollment_adjustment,
                fy21_funding_base: t.fy21_funding_base,
                transition_supplement: t.transition_supplement,
            }
        },
        preschool_special_education: {
            let p = &record.preschool_special_education;
            crate::PreschoolSpecialEducation {
                adm: p.adm,
                aid: p.aid,
                total: p.total,
                flat_component: p.flat_component(),
                unprorated: p.unprorated(),
            }
        },
        transportation: {
            let t = &record.transportation;
            crate::Transportation {
                public_riders: t.public_riders,
                nonpublic_riders: t.nonpublic_riders,
                community_riders: t.community_riders,
                weighted_riders: t.weighted_riders,
                per_rider_base: t.per_rider_base(),
                per_mile_base: t.per_mile_base(),
                paid_on_miles: t.paid_on_miles(),
                effective_state_share: record
                    .published_state_share
                    .unwrap_or(0.0)
                    .max(project::panel::TRANSPORT_MINIMUM_STATE_SHARE),
                school_bus: t.school_bus,
                mass_transit: t.mass_transit,
                other: t.other,
                efficiency: t.efficiency,
                density: t.density,
                efficiency_index: t.efficiency_index,
                district_density: t.district_density,
                fy21_base: t.fy21_base,
                guarantee: t.guarantee,
                total: t.total,
                special_education: t.special_education,
                special_education_unprorated: t.special_education_unprorated(),
            }
        },
        supplements: crate::Supplements {
            stars: record.performance.stars,
            progress: record.performance.progress,
            performance_eligible: record.performance.eligible,
            performance: record.performance.amount,
            base_funding: record.supplements.base_funding,
            enrollment_change: record.supplements.enrollment_change,
            growth_eligible: record.supplements.growth_eligible,
            growth: record.supplements.growth,
            growth_forgone: record.supplements.forgone(record.categorical_enrolled_adm),
        },
        house_districts: house_districts.to_vec(),
        adm,
        current_year_adm: record.current_year_adm,
        base_cost_build_up: build_up(record),
        property_tax: taxes.cloned().unwrap_or_default(),
        spending_by_function: functions.copied(),
        base_cost_per_pupil: record.base_cost_per_pupil,
        aggregate_base_cost: record.aggregate_base_cost,
        base_cost_state_share: record.base_cost_state_share,
        categorical_funding: record.categorical_funding(),
        base_cost_denominated_categoricals: record.base_cost_denominated_categoricals(),
        dpia_funding: record.categoricals.dpia,
        general_funding_base: record.transition.funding_base
            - record.transition.funding_base_econ_dis,
        dpia_funding_base: record.transition.funding_base_econ_dis,
        fy21_funding_base: record.transition.fy21_funding_base,
        guarantee_in_fy21_base: record.transition.guarantee_in_fy21_base,
        dpia_econ_disadvantaged_adm: record.dpia.economically_disadvantaged_adm,
        dpia_directly_certified_adm: record.dpia.directly_certified_adm,
        supplemental_wealth_index: record.targeted_assistance.fy19_wealth_index,
        supplement_eligible: record.targeted_assistance.supplement_eligible,
        // Recovered once, here, rather than in the browser: the share that was applied is
        // `max(the district's own, the floor in force)`, and dividing a published net figure by
        // a constant the browser would have to be told separately is how the two implementations
        // come to disagree.
        transportation_gross: transport_gross(record),
        transportation_guarantee: record.transportation.guarantee,
        transportation_state_share: record.published_state_share.unwrap_or(0.0),
        transportation_paid: record.transportation.total,
        guarantee_floor: record.guarantee_floor(),
        special_education: SpecialEducation {
            adm: record.special_education.adm,
            aid: record.special_education.aid,
        },
        dpia: Dpia {
            economically_disadvantaged_adm: record.dpia.economically_disadvantaged_adm,
            directly_certified_adm: record.dpia.directly_certified_adm,
            weighted_adm: record.dpia.weighted_adm,
            percentage: record.dpia.percentage,
            index: record.dpia.index,
        },
        targeted_assistance: TargetedAssistance {
            property_valuation: record.targeted_assistance.property_valuation,
            federal_gross_income: record.targeted_assistance.federal_gross_income,
            weighted_wealth: record.targeted_assistance.weighted_wealth,
            capacity_index: record.targeted_assistance.capacity_index,
            capacity_amount: record.targeted_assistance.capacity_amount,
            wealth_per_pupil: record.targeted_assistance.wealth_per_pupil,
            wealth_index: record.targeted_assistance.wealth_index,
            wealth_amount: record.targeted_assistance.wealth_amount,
            resident_adm: record
                .targeted_assistance
                .resident_adm(record.categorical_enrolled_adm),
            supplement_eligible: record.targeted_assistance.supplement_eligible,
        },
        capacity: capacity_of(record, prior),
        career_technical: CareerTechnical {
            fte: record.career_technical.fte,
            aid: record.career_technical.aid,
            associated_services: record.career_technical.associated_services,
        },
        english_learners: EnglishLearners {
            adm: record.english_learners.adm,
            aid: record.english_learners.aid,
        },
        gifted: Gifted {
            identification: record.gifted.identification,
            referral: record.gifted.referral,
            fte_k8: record.gifted.fte_k8,
            fte_9_12: record.gifted.fte_9_12,
            coordinator_units: record.gifted.coordinator_units,
            coordinator_aid: record.gifted.coordinator_aid,
            specialist_k8_units: record.gifted.specialist_k8_units,
            specialist_k8_aid: record.gifted.specialist_k8_aid,
            specialist_9_12_units: record.gifted.specialist_9_12_units,
            specialist_9_12_aid: record.gifted.specialist_9_12_aid,
            entirely_on_the_floor: record.gifted.entirely_on_the_floor(),
        },
        categorical_adm: record.categorical_enrolled_adm,
        categoricals: Categoricals {
            targeted_assistance: record.categoricals.targeted_assistance,
            special_education: record.categoricals.special_education,
            dpia: record.categoricals.dpia,
            english_learners: record.categoricals.english_learners,
            gifted: record.categoricals.gifted,
            career_technical: record.categoricals.career_technical,
        },
        formula_aid_per_pupil: record.core_foundation_funding / adm,
        realized_aid_per_pupil: record.realized_aid() / adm,
        biennium: biennium_of(biennium),
        typology: typology.map(|t| Typology {
            code: t.typology.code(),
            label: t.typology.label().to_string(),
            short: t.typology.short().to_string(),
            locale: t.typology.locale().map(|l| l.label().to_string()),
        }),
        guarantee: record.guarantee,
        at_minimum_state_share: record.at_minimum_state_share(),
        valuation_per_pupil: record
            .valuation_per_pupil
            .or_else(|| profile.and_then(|p| p.valuation_per_pupil)),
        effective_class1_millage: profile.and_then(|p| p.effective_class1_millage),
        voted_operating_millage: profile.and_then(|p| p.current_operating_millage),
        millage: millage_analysis(taxes, profile.and_then(|p| p.current_operating_millage)),
        regime: regime_counterfactual(record, taxes, recognized),
        operating_expenditure_per_pupil: profile.and_then(|p| p.operating_expenditure_per_pupil),
        economically_disadvantaged: profile.and_then(|p| p.economically_disadvantaged),
        enrollment_change: {
            let [first, _, last] = record.adm_history;
            (first > 0.0).then(|| last / first - 1.0)
        },
        adm_history: record.adm_history,
        long_run_enrollment_rate: record.long_run_enrollment_rate,
        finances: money.map_or_else(Vec::new, |f| {
            f.years
                .iter()
                .map(|year| FinanceYear {
                    fiscal_year: year.fiscal_year.0,
                    state_aid: year.unrestricted_aid,
                    // Property and income tax together: a district with an income tax and one
                    // without raise the local share differently, and a page comparing only
                    // property tax would understate the second. Both lines or neither — a sum
                    // over one reported half is not the local levy yield.
                    local_tax: match (year.property_tax, year.income_tax) {
                        (Some(property), Some(income)) => Some(property + income),
                        _ => None,
                    },
                    total_revenue: year.total_revenue,
                    total_expenditure: year.total_expenditure,
                    ending_cash: year.ending_cash,
                })
                .collect()
        }),
        casino: casino.map_or_else(Vec::new, |(years, _)| years.clone()),
        casino_counties: casino.and_then(|(_, counties)| *counties),
        designated: designated.map(|(listed, designated)| crate::Designated {
            listed: *listed,
            designated: *designated,
        }),
        nonpublic_schools: nonpublic_schools.to_vec(),
        outcome: outcome.map(|joined| DistrictOutcome {
            performance_index: joined.outcome.performance_index,
            performance_index_prior: joined.outcome.performance_index_prior,
            performance_index_earliest: joined.outcome.performance_index_earliest,
            progress_effect_size: joined.outcome.progress_effect_size,
            progress_effect_size_one_year: joined.outcome.progress_effect_size_one_year,
            per_enrolled_pupil: joined.outcome.per_enrolled_pupil(),
            per_equivalent_pupil: joined.outcome.per_equivalent_pupil,
            per_equivalent_pupil_federal: joined.outcome.per_equivalent_pupil_federal,
            per_equivalent_pupil_state_local: joined.outcome.per_equivalent_pupil_state_local,
            // The report card publishes these three as 0 to 100 and every other share this
            // bundle carries is a fraction. Converted here, at the one seam they cross, rather
            // than left for each consumer to remember — see `CONTRACT_VERSION` for what that
            // cost when it was not.
            economically_disadvantaged: joined
                .outcome
                .economically_disadvantaged
                .map(percent_to_fraction),
            english_learner: joined.outcome.english_learner.map(percent_to_fraction),
            students_with_disabilities: joined
                .outcome
                .students_with_disabilities
                .map(percent_to_fraction),
        }),
    }
}

/// The Census survey, year by year, as the historical view needs it.
///
/// Two measures joined on the year, both already computed and tested in
/// [`dispersion::ohio_panel`]: where a year's money came from, and how much of the gap between
/// the poorest and richest quartiles of districts each level of government closed.
///
/// The panel is the only thing in this feed that reaches before FY2020, and it has been sitting
/// in the workspace unexported — computed over by two Rust modules and a test, and invisible to
/// every reader who was not running `cargo`. That is the gap this closes.
///
/// FY2014 is absent because it is absent from the Bureau's archive under every naming the other
/// years use, so the series has a hole in it rather than an interpolation across it.
/// What year each block of this feed is measured in, read off the blocks themselves.
///
/// # Why nothing here is typed
///
/// Because the prose version was wrong. `Bundle::provenance` is a hand-written paragraph naming
/// every year in the feed, and it said **"millage is TY2023"** while all 609 districts carried
/// `tax_year: 2024`. Nothing could have caught it: a sentence and a column cannot disagree in a
/// way a compiler or a test notices, and the sentence is the half a reader sees.
///
/// So every label below is derived — from `MODEL_YEAR`, from the maximum tax year actually
/// present, from the ends of the series. A year that moves in the data moves here, and the
/// stale-label failure is structurally unavailable rather than merely unlikely.
///
/// The report card is the exception that proves the rule, and it is handled at
/// [`REPORT_CARD_YEAR`]: it is a school year, so there is no number in the extract to read it
/// off. It is a named constant with a test against the fixture rather than a string typed into a
/// page.
fn series_years(
    districts: &[District],
    history: &[HistoryYear],
    appropriations: &[AppropriationYear],
    meal_program: &[MealProgramYear],
    casino: &[CasinoYear],
    funding_units: &FundingUnits,
) -> Vec<SeriesYear> {
    let mut out = vec![
        SeriesYear {
            series: "formula".into(),
            kind: YearKind::Fiscal,
            label: format!("FY{}", MODEL_YEAR.0),
            source: "DEW FY27 TRAD State Foundation Funding Calculator".into(),
        },
        SeriesYear {
            series: "outcome.performance".into(),
            kind: YearKind::School,
            label: REPORT_CARD_YEAR.into(),
            source: "Ohio School Report Card".into(),
        },
        SeriesYear {
            series: "outcome.spending".into(),
            kind: YearKind::Fiscal,
            label: format!("FY{REPORT_CARD_SPENDING_YEAR}"),
            source: "Ohio School Report Card, expenditure download".into(),
        },
        SeriesYear {
            series: "profile".into(),
            kind: YearKind::Fiscal,
            label: format!("FY{PROFILE_YEAR}"),
            source: "DEW District Profile Report".into(),
        },
        // The year before `formula`, whose three capacity measures the local capacity card sets
        // beside this year's. The middle year of the biennium is the FY2026 model's year.
        SeriesYear {
            series: "formula.prior".into(),
            kind: YearKind::Fiscal,
            label: format!("FY{}", project::biennium::MIDDLE_YEAR.0),
            source: "DEW FY26 TRAD State Foundation Funding Calculator".into(),
        },
        // The span, derived from the module's own endpoints rather than written. Three files and
        // three years; the label is a range because no single year is the figure's year.
        SeriesYear {
            series: "biennium".into(),
            kind: YearKind::Fiscal,
            label: label_span(project::biennium::BASELINE_YEAR.0, MODEL_YEAR.0, "FY"),
            source: "DEW FY25 final payment report, FY26 and FY27 funding calculators".into(),
        },
    ];

    // The maximum rather than a constant, and the maximum of what is *in the feed* rather than of
    // what the source file holds. This is the field the provenance paragraph got wrong.
    if let Some(year) = districts
        .iter()
        .filter_map(|d| d.millage.as_ref())
        .map(|m| m.tax_year)
        .max()
    {
        out.push(SeriesYear {
            series: "millage".into(),
            kind: YearKind::Tax,
            label: year.to_string(),
            source: "Department of Taxation, Table SD-1".into(),
        });
    }

    if let Some((first, last)) = span(
        districts
            .iter()
            .flat_map(|d| d.property_tax.iter().map(|p| p.tax_year)),
    ) {
        out.push(SeriesYear {
            series: "property_tax".into(),
            kind: YearKind::Tax,
            label: label_span(first, last, ""),
            source: "Department of Taxation, Table SD-1".into(),
        });
    }

    if let Some((first, last)) = span(
        districts
            .iter()
            .flat_map(|d| d.finances.iter().map(|f| f.fiscal_year)),
    ) {
        out.push(SeriesYear {
            series: "finances".into(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "District five-year forecast filings, R.C. 5705.391".into(),
        });
    }

    if let Some((first, last)) = span(history.iter().map(|h| h.fiscal_year)) {
        out.push(SeriesYear {
            series: "history".into(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "Census Bureau, Annual Survey of School System Finances".into(),
        });
        // The cross-state comparison is one year of the same survey. Separate from `history`
        // because a card placing Ohio among the states is showing that year alone, and a chip
        // reading FY2009-FY2024 there would be describing the wrong thing.
        //
        // It used to read `last` — the panel's own final year — on the assumption that the two
        // files end together. They did until the panel reached FY2023 from the Bureau's file while
        // the national district file stayed at NCES's FY2022, and the chip then labelled FY2022
        // data FY2024. The year now comes from the module that owns that fixture.
        out.push(SeriesYear {
            series: "national".into(),
            kind: YearKind::Fiscal,
            label: format!("FY{}", dispersion::national_peers::FISCAL_YEAR),
            source: "Census Bureau, Annual Survey of School System Finances".into(),
        });
    }

    // The enrollment counts the formula runs on, which span three years inside a single FY2027
    // model — and the last of them is partly departmental estimate rather than observation.
    if let Some((first, last)) = span(districts.iter().flat_map(|d| {
        d.adm_history
            .iter()
            .enumerate()
            .map(|(i, _)| MODEL_YEAR.0 - 3 + u16::try_from(i).unwrap_or(0))
    })) {
        out.push(SeriesYear {
            series: "enrollment".into(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "DEW calculator, ADM Data sheet; the last year is partly estimate".into(),
        });
    }

    if let Some((first, last)) = span(appropriations.iter().map(|a| a.fiscal_year)) {
        out.push(SeriesYear {
            series: "appropriations".into(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "Legislative Service Commission, enacted appropriations".into(),
        });
    }

    if let Some((first, last)) = span(meal_program.iter().map(|m| m.fiscal_year)) {
        out.push(SeriesYear {
            series: "meal_program".into(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "Office for Child Nutrition, MR-81".into(),
        });
    }

    // Read off the statewide block rather than off the districts, because the two do not span the
    // same years for every district — a district that took nothing in a year has no row for it —
    // and the chip has to describe the series the card is showing.
    if let Some((first, last)) = span(casino.iter().map(|c| c.fiscal_year)) {
        out.push(SeriesYear {
            series: "casino".into(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "Department of Taxation, county student distribution".into(),
        });
    }

    // Four rows for six units and three lines, because the year is a property of the source and
    // three sources answer for all of them. Two of these are fiscal years of a model and one is
    // a school year of an account, which is exactly why the table takes its labels from here
    // instead of from a heading: the rows are on more than one reckoning and every one of them
    // has to say which.
    out.push(SeriesYear {
        series: "funding_units.district".into(),
        kind: YearKind::Fiscal,
        label: format!("FY{}", MODEL_YEAR.0),
        source: "DEW FY27 TRAD State Foundation Funding Calculator".into(),
    });
    out.push(SeriesYear {
        series: "funding_units.community".into(),
        kind: YearKind::Fiscal,
        label: format!("FY{}", dispersion::community_school_funding::FISCAL_YEAR),
        source: "DEW FY27 community school funding calculator".into(),
    });
    out.push(SeriesYear {
        series: "funding_units.scholarship".into(),
        kind: YearKind::School,
        // Derived from the report's fiscal year rather than typed. The report is the one source
        // in this feed that names its own coverage only in prose.
        label: project::scholarship::report::school_year(),
        source: "DEW 2025 Scholarship Annual Report".into(),
    });
    out.push(SeriesYear {
        series: funding_units.nonpublic_support.series.clone(),
        kind: YearKind::Fiscal,
        label: format!("FY{}", funding_units.nonpublic_support.fiscal_year),
        source: "Legislative Service Commission, Category 3 nonpublic school support".into(),
    });
    for channel in &funding_units.nonpublic_support.federal {
        out.push(SeriesYear {
            series: channel.series.clone(),
            kind: YearKind::Fiscal,
            label: format!("FY{}", channel.fiscal_year),
            source: match channel.slug.as_str() {
                "eans" => "Legislative Service Commission, Catalog of Budget Line Items, fund 3HQ0",
                _ => "DEW IDEA Part B final allocations",
            }
            .into(),
        });
    }
    let support = &funding_units.nonpublic_support;
    if let Some((first, last)) = span(support.octobers.iter().map(|o| o.fiscal_year)) {
        out.push(SeriesYear {
            series: support.octobers_series.clone(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "DEW nonpublic school October enrollment files, 1977-78 onward".into(),
        });
    }
    if let Some((first, last)) = span(support.rates.iter().map(|r| r.fiscal_year)) {
        out.push(SeriesYear {
            series: support.rates_series.clone(),
            kind: YearKind::Fiscal,
            label: label_span(first, last, "FY"),
            source: "Legislative Service Commission greenbooks over DEW October enrollment".into(),
        });
    }
    out.push(SeriesYear {
        series: support.placement.series.clone(),
        kind: YearKind::School,
        // The October file's own school-year column, not a label derived from the fiscal year.
        label: project::ledger::nonpublic_enrolment::buildings(support.placement.fiscal_year)
            .first()
            .map(|b| b.school_year.clone())
            .unwrap_or_default(),
        source: "DEW nonpublic school October enrollment, placed by the Census geocoder".into(),
    });
    out.push(SeriesYear {
        series: "designated".into(),
        kind: YearKind::School,
        // The list's own vintage, from the module that owns the fixture. A school year because
        // R.C. 3310.03 designates a building for a year of enrolment, and the list is published
        // the autumn before it — so it is ahead of every other year in this feed, not behind.
        label: dispersion::designated::SCHOOL_YEAR.into(),
        source: "DEW EdChoice designated building list".into(),
    });

    out
}

/// The lowest and highest of an iterator of years, or `None` if it is empty.
fn span(years: impl Iterator<Item = u16>) -> Option<(u16, u16)> {
    let mut sorted: Vec<u16> = years.collect();
    sorted.sort_unstable();
    Some((*sorted.first()?, *sorted.last()?))
}

/// `FY2020-FY2025`, or just `FY2025` where the span is one year.
///
/// A range collapsed to its single member rather than printed as `FY2025-FY2025`, because a chip
/// reading the latter tells a reader there is a span to think about when there is not.
fn label_span(first: u16, last: u16, prefix: &str) -> String {
    if first == last {
        format!("{prefix}{last}")
    } else {
        format!("{prefix}{first}-{prefix}{last}")
    }
}

/// The six funding units of R.C. 3317.022, sized from three sources.
///
/// # The district unit is the only one the rest of this feed describes
///
/// Its amount is [`Statewide::realized_aid_total`] — the same figure every other statewide card
/// shows — so the table cannot say one thing while the page beside it says another. The
/// community and STEM unit comes from the department's FY2027 community school model, on the
/// same vintage and the same basis as the district unit and therefore comparable to it. The four
/// scholarship units come from the 2025 Scholarship Annual Report, which is a school year and an
/// actual: not comparable to either, and labelled so it cannot be added to them.
///
/// The choice of source for the community unit is `.yidam/decisions/`
/// `sizing-the-five-units-beside-the-district`. The F-33 receiving side was the alternative, and
/// at FY2024 it carries no community school at all.
fn funding_units(districts: &[District], statewide: &Statewide) -> FundingUnits {
    use project::scholarship::report;
    use project::scholarship::units;

    let vintage = dispersion::community_school_funding::Vintage::CURRENT;
    let community = dispersion::community_school_funding::schools(vintage);
    let paid = report::programmes();
    let channel = report::channel();

    let mut out = Vec::with_capacity(units::UNITS.len());
    for unit in units::UNITS {
        // The two units with no programmes are the two with their own model; the other four are
        // the report's, and their amounts are sums over the programmes named here.
        let programmes: Vec<FundingUnitProgramme> = unit
            .programmes
            .iter()
            .filter_map(|slug| {
                let programme = paid.get(*slug)?;
                // Read off the cell rather than off the slug, so the flag describes the fixture
                // and not this function's memory of it.
                let derived = programme.expenditure.is_none();
                let expenditure = match programme.expenditure {
                    Some(published) => published,
                    // The blank cell is the extract's assertion that the report publishes no
                    // total for this programme, and the sum of the six category figures it does
                    // publish lives beside the fixture rather than in it. Defaulting to zero
                    // here would turn that absence into a programme that spent nothing.
                    None => {
                        assert_eq!(
                            *slug,
                            report::DERIVED,
                            "`{slug}` publishes no expenditure and no derived total is held for it"
                        );
                        report::JON_PETERSON_DERIVED_EXPENDITURE
                    }
                };
                Some(FundingUnitProgramme {
                    slug: (*slug).to_string(),
                    name: programme.name.clone(),
                    node: units::node(slug).unwrap_or_default().to_string(),
                    students: programme.students,
                    expenditure,
                    derived,
                })
            })
            .collect();

        let (series, basis, amount, derived, students, recipients, noun) = match unit.slug {
            "district" => (
                "funding_units.district",
                "model",
                statewide.realized_aid_total,
                0.0,
                Some(districts.iter().map(|d| d.adm).sum()),
                Some(districts.len()),
                "districts",
            ),
            "community-stem" => (
                "funding_units.community",
                "model",
                community.iter().map(|s| s.total_state_support).sum(),
                0.0,
                Some(community.iter().map(|s| s.enrolled_adm).sum()),
                Some(community.len()),
                "schools",
            ),
            _ => (
                "funding_units.scholarship",
                "report",
                programmes.iter().map(|p| p.expenditure).sum(),
                programmes
                    .iter()
                    .filter(|p| p.derived)
                    .map(|p| p.expenditure)
                    .sum(),
                Some(programmes.iter().map(|p| p.students).sum()),
                // Deliberately none. The report does not say which district a scholarship was
                // charged against and nothing published does, so a recipient count here would
                // have to be invented.
                None,
                "",
            ),
        };

        out.push(FundingUnit {
            slug: unit.slug.to_string(),
            name: unit.name.to_string(),
            authority: unit.authority.to_string(),
            series: series.to_string(),
            basis: basis.to_string(),
            amount,
            derived,
            students,
            recipients,
            recipients_noun: noun.to_string(),
            programmes,
        });
    }

    // The four scholarship units are the whole of the report, so their amounts have to sum to
    // the channel it publishes. An assertion rather than a test because the join is here: a unit
    // that lost a programme would otherwise publish a smaller channel with no diff anywhere.
    let channelled: f64 = out
        .iter()
        .filter(|u| u.basis == "report")
        .map(|u| u.amount)
        .sum();
    debug_assert!(
        (channelled - channel.total).abs() < 0.01,
        "the scholarship units sum to {channelled} and the channel is {}",
        channel.total
    );

    FundingUnits {
        authority: "R.C. 3317.022".to_string(),
        units: out,
        nonpublic_support: nonpublic_support(districts),
    }
}

/// Category 3 nonpublic school support, at the last year all three lines answer for.
///
/// One year and not a series: this block sits beside six funding units at one year apiece, and a
/// twenty-five-year panel next to them would be answering a question nobody on that card asked.
/// The year is read off the fixture rather than named, so a closed edition moves it.
fn nonpublic_support(districts: &[District]) -> NonpublicSupport {
    use project::ledger::nonpublic_support as source;

    // The base is irrelevant — only `nominal` is carried — but the call has to name one, and the
    // model year is the one every other block in this feed is anchored to.
    let combined = source::category_three(MODEL_YEAR);
    let year = combined.last();
    let fiscal_year = year.map_or(MODEL_YEAR.0, |y| y.fiscal_year);

    let titles = [
        (
            source::AUXILIARY_SERVICES,
            "Auxiliary Services",
            "R.C. 3317.024(E), 3317.06 and 3317.062",
            "auxiliary-services",
        ),
        (
            source::ADMINISTRATIVE_COST_REIMBURSEMENT,
            "Nonpublic Administrative Cost Reimbursement",
            "R.C. 3317.063",
            "nonpublic-administrative-cost-reimbursement",
        ),
        (
            source::AUXILIARY_SERVICES_REIMBURSEMENT,
            "Auxiliary Services Reimbursement",
            "R.C. 3317.064",
            "auxiliary-services",
        ),
    ];

    NonpublicSupport {
        series: "funding_units.nonpublic_support".to_string(),
        fiscal_year,
        kind: year.map_or_else(|| "appropriation".to_string(), |y| y.kind.clone()),
        total: year.map_or(0.0, |y| y.nominal),
        lines: titles
            .into_iter()
            .map(|(ali, name, authority, node)| NonpublicSupportLine {
                ali: ali.to_string(),
                name: name.to_string(),
                authority: authority.to_string(),
                amount: source::series(ali, MODEL_YEAR)
                    .into_iter()
                    .find(|y| y.fiscal_year == fiscal_year)
                    .map_or(0.0, |y| y.nominal),
                node: node.to_string(),
            })
            .collect(),
        federal: nonpublic_federal(fiscal_year),
        octobers: project::ledger::nonpublic_enrolment::sector()
            .into_iter()
            .map(|october| NonpublicOctober {
                fiscal_year: october.fiscal_year,
                floor: october.floor,
                ceiling: october.ceiling,
                censored: october.censored,
                exact: october.exact,
            })
            .collect(),
        octobers_series: "funding_units.nonpublic_octobers".to_string(),
        rates: nonpublic_rates(),
        rates_series: "funding_units.nonpublic_rate".to_string(),
        placement: nonpublic_placement(districts),
    }
}

/// Auxiliary services per pupil, nominal, each year as the quotient or the interval it leaves.
///
/// [`project::auxiliary_rate::Rate::statutory`] where it exists, and the masked building sheet's
/// bound where it does not. A year with neither is dropped rather than drawn at zero.
fn nonpublic_rates() -> Vec<NonpublicRate> {
    project::auxiliary_rate::rates()
        .into_iter()
        .filter_map(|rate| {
            let (low, high, exact) = match (rate.statutory(), rate.bound) {
                (Some(quotient), _) => (quotient, quotient, true),
                (None, Some((low, high))) => (low, high, false),
                (None, None) => return None,
            };
            Some(NonpublicRate {
                fiscal_year: rate.fiscal_year,
                low,
                high,
                exact,
            })
        })
        .collect()
}

/// The fiscal year of the latest October with a building sheet: the one district pages list.
fn nonpublic_october() -> u16 {
    project::ledger::nonpublic_enrolment::span().1
}

/// The latest October's schools grouped by district IRN, as a district page carries them.
///
/// A building with no kindergarten-through-twelve block is dropped; October 2025 has none.
fn nonpublic_schools_by_district() -> HashMap<String, Vec<NonpublicSchool>> {
    project::ledger::nonpublic_location::by_district(nonpublic_october())
        .into_iter()
        .map(|(district, buildings)| {
            let schools = buildings
                .into_iter()
                .filter_map(|building| {
                    let k12 = building.k12?;
                    Some(NonpublicSchool {
                        irn: building.irn,
                        name: building.school,
                        floor: k12.floor,
                        ceiling: k12.ceiling,
                        censored: k12.censored,
                    })
                })
                .collect();
            (district, schools)
        })
        .collect()
}

/// How far the district pages reach into the latest October. See [`NonpublicPlacement`].
fn nonpublic_placement(districts: &[District]) -> NonpublicPlacement {
    let fiscal_year = nonpublic_october();
    let groups = project::ledger::nonpublic_location::by_district(fiscal_year);
    NonpublicPlacement {
        series: "nonpublic_schools".to_string(),
        fiscal_year,
        schools: project::ledger::nonpublic_enrolment::buildings(fiscal_year).len(),
        placed: groups.values().map(Vec::len).sum(),
        listed: districts.iter().map(|d| d.nonpublic_schools.len()).sum(),
    }
}

/// The federal channels beside Category 3, each at the last year its source answers for.
///
/// Not summed into [`NonpublicSupport::total`] and not given Category 3's year: EANS last spent in
/// FY2026 and the allocation panel stops at FY2024, while Category 3 runs to the model year. A
/// shared year would put a zero beside an appropriation, or an appropriation beside nothing.
fn nonpublic_federal(category_three_year: u16) -> Vec<NonpublicFederal> {
    use project::ledger::nonpublic_federal as source;

    let mut out = Vec::new();
    if let Some(year) = source::eans(MODEL_YEAR).last() {
        out.push(NonpublicFederal {
            slug: "eans".to_string(),
            name: "Emergency Assistance to Non-Public Schools".to_string(),
            authority: "Pub. L. 116-260 div. M §312(d); Pub. L. 117-2 §2002".to_string(),
            series: "funding_units.nonpublic_federal.eans".to_string(),
            fiscal_year: year.fiscal_year,
            kind: year.kind.clone(),
            amount: year.nominal,
            ended: year.fiscal_year < category_three_year,
            class: "program".to_string(),
            node: "emergency-assistance-to-nonpublic-schools".to_string(),
        });
    }
    if let Some(year) = source::idea_part_b().last() {
        out.push(NonpublicFederal {
            slug: "idea-proportionate-share".to_string(),
            name: "IDEA Part B proportionate share".to_string(),
            authority: "20 U.S.C. 1412(a)(10); 34 CFR 300.133".to_string(),
            series: "funding_units.nonpublic_federal.idea".to_string(),
            fiscal_year: year.fiscal_year,
            kind: "allocation".to_string(),
            amount: year.proportionate_share,
            ended: false,
            class: "revenue-stream".to_string(),
            node: "idea-part-b".to_string(),
        });
    }
    out
}

fn history() -> Vec<HistoryYear> {
    let equalization = equalization_by_year();
    revenue_mix_by_year()
        .into_iter()
        .map(|(fiscal_year, mix)| {
            // Every year in the mix has an equalization figure — both are computed over the same
            // comparable rows — but defaulting rather than unwrapping keeps a future year with
            // too few districts to quartile from taking the whole feed down.
            let gap = equalization.get(&fiscal_year).copied().unwrap_or_default();
            HistoryYear {
                fiscal_year,
                districts: mix.districts,
                local_share: mix.local,
                state_share: mix.state,
                federal_share: mix.federal,
                poorest_local_per_pupil: gap.poorest_local,
                richest_local_per_pupil: gap.richest_local,
                gap_per_pupil: gap.gap,
                state_closes_per_pupil: gap.state_closes,
                federal_closes_per_pupil: gap.federal_closes,
            }
        })
        .collect()
}

/// What the General Assembly appropriated, year by year.
///
/// Computed and tested in [`project::appropriations`], which excludes the property tax
/// reimbursement lines and joins two publications so the enacted series is continuous — the
/// Catalog of Budget Line Items answers for FY2006-07 and FY2012-13 and the workbooks for
/// everything else.
///
/// Unlike [`meal_program`] this **is** passed to [`deflator_years`]. It is dollars across
/// twenty-six years, and CPI-U roughly doubles across them: the nominal series grows by half and
/// the real one is close to flat, so a page showing this without the index does not merely lose
/// precision, it reports the opposite of what happened.
fn appropriation_block() -> Vec<AppropriationYear> {
    // The base year is irrelevant here — only `nominal` is carried into the feed, and the web
    // layer deflates against `bundle.deflator` like every other financial view. Passing the model
    // year keeps the call honest rather than inventing a base the feed does not use.
    let by_year: HashMap<u16, usize> = appropriations::enacted_history(MODEL_YEAR)
        .into_iter()
        .map(|y| (y.fiscal_year, y.items))
        .collect();

    let mut totals: BTreeMap<u16, (f64, f64)> = BTreeMap::new();
    let mut from_catalog: BTreeSet<u16> = BTreeSet::new();
    // Which years the workbook series answers for. Everything else came from the Catalog, and the
    // rule is read off the fixture rather than hard-coded, so a later extraction that closes
    // FY2012-13 from the workbooks re-labels these rows without anyone editing a list of years.
    let workbook_years: BTreeSet<u16> = appropriations::lines()
        .into_iter()
        .filter(|l| l.kind == "enacted")
        .map(|l| l.fiscal_year)
        .collect();

    for line in appropriations::enacted_lines() {
        if appropriations::is_tax_reimbursement(&line.line_item, line.fiscal_year) {
            continue;
        }
        if !workbook_years.contains(&line.fiscal_year) {
            from_catalog.insert(line.fiscal_year);
        }
        let entry = totals.entry(line.fiscal_year).or_insert((0.0, 0.0));
        entry.0 += line.amount;
        // `AsEnacted` and not `FormulaLines`: this is the level the site publishes and the
        // numerator of the share it renders, so it should be what the act appropriated for
        // foundation aid rather than the comparable subset. Nothing here differences it.
        if Basis::AsEnacted.covers(&line) {
            entry.1 += line.amount;
        }
    }

    // The four years before the workbook series, from the acts themselves. Kept separate down to
    // here rather than merged into `enacted_lines`, because the acts are a different publisher
    // reading a different document and the row that says so is `source`.
    let from_acts = session_laws::department_total();
    let act_foundation = session_laws::foundation_funding();
    let act_items = session_laws::items_by_year();

    from_acts
        .into_iter()
        .map(|(fiscal_year, enacted)| AppropriationYear {
            fiscal_year,
            enacted,
            foundation_funding: act_foundation
                .get(&fiscal_year)
                .copied()
                .unwrap_or_default(),
            items: act_items.get(&fiscal_year).copied().unwrap_or_default(),
            source: "act".to_string(),
        })
        .chain(
            totals
                .into_iter()
                .map(
                    |(fiscal_year, (enacted, foundation_funding))| AppropriationYear {
                        fiscal_year,
                        enacted,
                        foundation_funding,
                        items: by_year.get(&fiscal_year).copied().unwrap_or_default(),
                        source: if from_catalog.contains(&fiscal_year) {
                            "catalog"
                        } else {
                            "workbook"
                        }
                        .to_string(),
                    },
                ),
        )
        .collect()
}

// The lines the formula itself is paid from — `200501`, `200550`, `200612` — used to be defined
// here, with the succession argument and the double-counting check that make summing all three
// safe. Both moved to `project::appropriations::FOUNDATION_LINES`: this constant was the original
// and two integration tests each restated it, so there were three lists and one argument. #158.

/// The department's appropriation lines, with the act that created each.
///
/// Computed in [`project::line_origins`] from the Catalog's legal-basis clause. The current
/// edition only — a line's origin does not change, so restating it once per edition would be
/// eighteen chances for two editions' wording to disagree and no way to adjudicate.
fn appropriation_lines() -> Vec<AppropriationLine> {
    line_origins::current()
        .into_iter()
        .map(|line| AppropriationLine {
            fund: line.fund,
            ali: line.ali,
            name: line.name,
            established_by: line.established_by,
            convened: line.general_assembly.map(line_origins::convened),
            general_assembly: line.general_assembly,
            discontinued: line.discontinued,
        })
        .collect()
}

/// The meal-program poverty share, year by year.
///
/// Computed and tested in [`dispersion::mr81`], which excludes non-public sponsors and the
/// sponsor-years whose published enrollment cannot be right. It reaches back to October 1998,
/// which is FY1999 and ten years before anything else in this feed.
///
/// # The panel is keyed by October and the feed by fiscal year
///
/// MR-81 is an October count, and the panel's year is the October's calendar year — the source
/// directory is `MR81_October_1998`. An October belongs to the fiscal year that began the July
/// before it, so October 1998 is FY1999. The feed calls the field `fiscal_year` and every reader
/// prints it with an `FY`, so it is converted here, once, by [`fiscal_year_of_october`]. Until #705
/// it was not, and every year on the meal-program card read one year early.
///
/// Deliberately not passed to [`deflator_years`]: every field here is a count or a share, so
/// there is nothing to deflate, and adding FY1998-FY2008 to the deflator would extend a price
/// index across years no dollar figure in the feed covers.
/// The casino county student fund by fiscal year, statewide.
///
/// **Every district the Department of Taxation pays**, which is around a thousand — not the 609
/// this feed carries. `dispersion::casino::by_fiscal_year` drops any fiscal year missing one of
/// its two payments, so a half-year at either end of the series is absent rather than reported as
/// a year that fell by half.
fn casino_statewide() -> Vec<CasinoYear> {
    dispersion::casino::by_fiscal_year()
        .into_iter()
        .map(|(fiscal_year, amount)| CasinoYear {
            fiscal_year,
            amount,
        })
        .collect()
}

/// The same fund per district, plus the county funds it was last paid out of.
///
/// Keyed on the IRN the tax department writes, which is the IRN the funding calculator writes for
/// every traditional district — a join checked in `crates/xcheck/tests/casino_distributions.rs`
/// rather than assumed here.
///
/// The county count comes from the **last** distribution in the panel rather than the last fiscal
/// year, because it is a fact about a district's catchment and the most recent statement of it is
/// the best one. A district absent from that distribution gets `None` rather than a stale count.
fn casino_by_district() -> HashMap<String, (Vec<CasinoYear>, Option<usize>)> {
    let complete: Vec<u16> = dispersion::casino::by_fiscal_year().into_keys().collect();
    let rows = dispersion::casino::panel();
    let last = rows
        .iter()
        .map(|row| row.month.as_str())
        .max()
        .unwrap_or_default()
        .to_string();

    let complete: BTreeSet<u16> = complete.into_iter().collect();
    let mut totals: BTreeMap<(String, u16), f64> = BTreeMap::new();
    let mut counties: HashMap<String, Option<usize>> = HashMap::new();
    for row in &rows {
        if complete.contains(&row.fiscal_year()) {
            *totals
                .entry((row.irn.clone(), row.fiscal_year()))
                .or_default() += row.amount;
        }
        if row.month == last {
            counties.insert(row.irn.clone(), row.counties);
        }
    }

    let mut out: HashMap<String, (Vec<CasinoYear>, Option<usize>)> = HashMap::new();
    for ((irn, fiscal_year), amount) in totals {
        if amount <= 0.0 {
            continue;
        }
        let entry = out.entry(irn).or_default();
        entry.0.push(CasinoYear {
            fiscal_year,
            amount,
        });
    }
    for (irn, span) in counties {
        out.entry(irn).or_default().1 = span;
    }
    out
}

fn meal_program() -> Vec<MealProgramYear> {
    poverty_share_by_year()
        .into_iter()
        .map(|(october, year)| MealProgramYear {
            fiscal_year: fiscal_year_of_october(october),
            sponsors: year.sponsors,
            enrollment: year.enrollment,
            approved: year.approved,
            identified: year.identified,
            share: year.share,
            floor: year.floor,
            ceiling: year.ceiling,
            without_applications: year.without_applications,
            streams: year.streams,
            // The upstream type carries the basis as a bool because it only has two states. The
            // feed writes the name, because a consumer reading `"basis": false` would have to
            // come back here to learn which count that was.
            basis: if year.basis_is_ce { "ce" } else { "adm" }.to_string(),
            comparable: year.comparable,
        })
        .collect()
}

/// The fiscal year an October count belongs to: the one that began the July before it.
fn fiscal_year_of_october(october: u16) -> u16 {
    october + 1
}

/// Every year either axis of the feed carries, oldest first.
fn deflator_years(
    districts: &[District],
    history: &[HistoryYear],
    appropriations: &[AppropriationYear],
) -> Vec<u16> {
    let mut years = covered_years(districts);
    years.extend(history.iter().map(|year| year.fiscal_year));
    years.extend(appropriations.iter().map(|year| year.fiscal_year));
    years.sort_unstable();
    years.dedup();
    years
}

/// Fiscal years the financial panel covers, oldest first.
fn covered_years(districts: &[District]) -> Vec<u16> {
    let mut years: Vec<u16> = districts
        .iter()
        .flat_map(|d| d.finances.iter().map(|y| y.fiscal_year))
        .collect();
    years.sort_unstable();
    years.dedup();
    years
}

/// Sum the per-district actuals into one statewide series.
fn statewide_finances(districts: &[District]) -> Vec<FinanceYear> {
    covered_years(districts)
        .into_iter()
        .map(|fiscal_year| {
            let mut total = FinanceYear {
                fiscal_year,
                state_aid: None,
                local_tax: None,
                total_revenue: None,
                total_expenditure: None,
                ending_cash: None,
            };
            // An unreported line is skipped, not added as zero — which is arithmetically the
            // same and is a different claim: the statewide figure is the sum over the districts
            // that reported, and `project::finances::INCOMPLETE` names the one that did not.
            // A year no district reported at all stays `null` rather than becoming a false $0.
            let add = |running: &mut Option<f64>, value: Option<f64>| {
                if let Some(value) = value {
                    *running = Some(running.unwrap_or(0.0) + value);
                }
            };
            for year in districts
                .iter()
                .flat_map(|d| d.finances.iter())
                .filter(|y| y.fiscal_year == fiscal_year)
            {
                add(&mut total.state_aid, year.state_aid);
                add(&mut total.local_tax, year.local_tax);
                add(&mut total.total_revenue, year.total_revenue);
                add(&mut total.total_expenditure, year.total_expenditure);
                add(&mut total.ending_cash, year.ending_cash);
            }
            total
        })
        .collect()
}

/// Recompute the twenty-two elements behind one district's base cost.
///
/// The rest of this feed quotes the department: `project::panel` reads its published model and
/// passes the figures through. This is the one place that does the arithmetic instead, using the
/// district's own grade-band enrollment and the FY2027 statewide factor set — and it reconciles
/// against the published aggregate rather than replacing it, because a computed figure that
/// quietly disagreed with the department's would be worse than no figure at all.
///
/// The reproduction is proved across the whole panel in
/// `crates/foundation/tests/department_model_fy27.rs`: worst deviation $1.09 on $11.77 billion.
fn build_up(record: &DistrictRecord) -> BaseCostBuildUp {
    let computed = aggregate_base_cost(&record.enrollment, &StatewideFactors::fy2027());
    let (a, b, c, d) = (
        computed.teacher,
        computed.student_support,
        computed.district_leadership,
        computed.building_leadership,
    );
    BaseCostBuildUp {
        classroom_teachers: a.classroom,
        special_teachers: a.special,
        substitutes: a.substitute,
        professional_development: a.professional_development,
        teachers: a.total,
        counselors: b.counselors,
        librarians: b.librarians,
        wellness: b.wellness,
        academic_cocurricular: b.academic_cocurricular,
        safety: b.safety,
        supplies: b.supplies,
        technology: b.technology,
        student_support: b.total,
        superintendent: c.superintendent,
        treasurer: c.treasurer,
        other_administrators: c.other_administrators,
        fiscal_support: c.fiscal_support,
        emis: c.emis,
        leadership_support: c.leadership_support,
        itc: c.itc,
        district_leadership: c.total,
        building_leadership_staff: d.leadership,
        building_support: d.support,
        building_operation: d.operation,
        building_leadership: d.total,
        athletic_cocurricular: computed.athletic_cocurricular,
        funded_classroom_teachers: a.funded_classroom_teachers,
        funded_special_teachers: a.funded_special_teachers,
        computed_aggregate: computed.aggregate,
        published_aggregate: record.aggregate_base_cost,
        residual: computed.aggregate - record.aggregate_base_cost,
    }
}

/// Every tax year of SD-1 for a district, keyed by IRN and ordered oldest first.
///
/// Ordered because the page reads it as a change rather than as independent years, and a
/// reversed sequence would silently invert every direction it reports. Consumers that want a
/// change should take the **last two**, not the ends — see [`millage_analysis`].
fn property_taxes() -> HashMap<String, Vec<PropertyTaxYear>> {
    // `dispersion::sd1::by_district` already groups and orders. The zeros below are this feed's
    // substitution and not the reader's: the abstract distinguishes a district that reports no
    // railroad property from one that reports none, and the serialized model has no way to carry
    // an absence, so the substitution is made here where it is visible.
    dispersion::sd1::by_district()
        .into_iter()
        .map(|(irn, years)| {
            let rows = years
                .into_iter()
                .map(|row| PropertyTaxYear {
                    tax_year: row.tax_year,
                    class1_value: row.class1_value.unwrap_or(0.0),
                    class2_value: row.class2_value.unwrap_or(0.0),
                    public_utility_value: row.public_utility_value.unwrap_or(0.0),
                    total_value: row.total_value.unwrap_or(0.0),
                    agricultural_value: row.agricultural_value.unwrap_or(0.0),
                    residential_value: row.residential_value.unwrap_or(0.0),
                    commercial_value: row.commercial_value.unwrap_or(0.0),
                    industrial_value: row.industrial_value.unwrap_or(0.0),
                    mineral_value: row.mineral_value.unwrap_or(0.0),
                    railroad_value: row.railroad_value.unwrap_or(0.0),
                    class1_rate: row.class1_rate.unwrap_or(0.0),
                    class2_rate: row.class2_rate.unwrap_or(0.0),
                    class1_taxes_charged: row.class1_taxes_charged.unwrap_or(0.0),
                    class2_taxes_charged: row.class2_taxes_charged.unwrap_or(0.0),
                    real_property_taxes_charged: row.real_property_taxes_charged.unwrap_or(0.0),
                    public_utility_taxes_charged: row.public_utility_taxes_charged.unwrap_or(0.0),
                    value_per_pupil: row.value_per_pupil.unwrap_or(0.0),
                    adm: row.adm.unwrap_or(0.0),
                })
                .collect();
            (irn, rows)
        })
        .collect()
}

/// Run H.B. 920 against a district, instead of describing it.
///
/// The [`millage`] crate has been in the workspace since the corpus first asserted that the
/// twenty-mill floor is a regime switch rather than a threshold. Nothing called it. This does.
///
/// # Why the prediction runs from last year's effective rate, not from voted millage
///
/// [`millage::effective_millage`] takes the rate *before* this round of reduction. Across a
/// levy's whole life that is the voted rate against the valuation when it passed — but each
/// district's levies passed in different years against different bases, and Table SD-1 does not
/// publish carryover valuation. Year over year the recursion is exact and needs neither: the
/// prior effective rate already embeds every reduction before it, so scaling it by the change in
/// Class I value gives what the factors alone would produce this year.
///
/// The gap between that and the observed rate is the point of the exercise. Reduction factors
/// reach neither new construction nor newly voted millage, so the residual is what they did not
/// touch — and its sign says which.
///
/// # The last two years, not the first and last
///
/// "Year over year the recursion is exact" is a claim about *consecutive* years, and it is the
/// only reason this can skip carryover valuation. SD-1 carried two tax years when this was
/// written, so `first()` and `last()` were consecutive and the distinction did not exist. It
/// carries four now — added for `regime_diff::recognized_valuation` — and `first()` would quietly
/// become TY2021, turning a one-year recursion into a three-year one that spans a reappraisal.
/// The rate would still be a rate and the page would still render; it would simply be wrong.
fn millage_analysis(
    years: Option<&Vec<PropertyTaxYear>>,
    voted: Option<f64>,
) -> Option<MillageAnalysis> {
    let years = years?;
    let [before, after] = match years.as_slice() {
        [.., before, after] => [before, after],
        _ => return None,
    };
    debug_assert_eq!(
        after.tax_year,
        before.tax_year + 1,
        "the recursion is only exact between consecutive years"
    );
    if before.class1_value <= 0.0 || after.class1_value <= 0.0 {
        return None;
    }

    let result = millage::effective_millage(
        before.class1_rate,
        before.class1_value,
        after.class1_value,
        AgencyType::City,
    )
    .ok()?;

    Some(MillageAnalysis {
        tax_year: after.tax_year,
        prior_rate: before.class1_rate,
        observed_rate: after.class1_rate,
        predicted_rate: result.effective,
        residual: after.class1_rate - result.effective,
        at_floor: result.status.valuation_growth_reaches_revenue(),
        // Against the voted rate the profile publishes, which is a TY2023 figure — so this is
        // the reduction as of that year, not as of `after`. Stated rather than interpolated.
        cumulative_reduction: voted
            .filter(|v| *v > 0.0)
            .map(|v| 1.0 - (before.class1_rate / v)),
        // One mill against the real property base, per pupil: the local half of the formula
        // reduced to the number that makes its inequality legible.
        //
        // Over Table SD-1's own ADM, recovered from the two figures it publishes, rather than
        // over the formula's base cost ADM. The card puts this beside `value_per_pupil` from the
        // same row, and two per-pupil figures side by side have to share a denominator or the
        // reader is silently comparing a tax-year headcount to a funding-year weighted one.
        yield_per_mill_per_pupil: if after.value_per_pupil > 0.0 && after.total_value > 0.0 {
            let adm = after.total_value / after.value_per_pupil;
            millage::yield_of(1.0, after.class1_value + after.class2_value) / adm
        } else {
            0.0
        },
    })
}

/// The mechanism the Fair School Funding Plan replaced, run at current inputs.
///
/// [`regime_diff::at_fy2027`] holds the plan's own base cost fixed and substitutes the local
/// share: the charge-off's flat statutory millage against valuation, in place of the local
/// capacity measure. Everything but `mills_short_of_charge_off` comes straight from the crate.
///
/// # Which valuation per pupil, and why it has to be the department of education's
///
/// The charge-off was subtracted from a district's computed cost, and that cost is expressed per
/// pupil on the funding formula's enrolled ADM. Table SD-1 publishes the *same* taxable valuation
/// over a different pupil count — its own, which includes children the district does not teach —
/// and the two differ by a factor of 2.2 in Youngstown. Using SD-1's figure here would subtract a
/// local share computed on one denominator from a cost computed on another, and would change the
/// answer for hundreds of districts. So the counterfactual runs on the profile report's basis and
/// only the phantom-revenue comparison, which is rate against rate, touches SD-1.
///
/// # And it runs on recognized valuation, which is a correction
///
/// The charge-off was applied to recognized valuation — total taxable value with a reappraisal's
/// inflationary increase phased in over three years. This corpus recorded a wrong definition of
/// that term and so computed on the full value, overstating the charge-off by a median $493 per
/// pupil. `recognized_share` carries the per-district ratio and `overstated_by` carries what the
/// old base was adding, because the page should be able to show the correction rather than only
/// its result.
/// R.C. 3317.017's local capacity for one district, with each term of the blend on its own.
///
/// The inputs are the calculator's, read rather than reconstructed, exactly as
/// `xcheck/tests/against_the_departments_own_capacity.rs` builds them — and that test is what
/// says this reproduces the department's `[b1] Per Pupil Capacity Amount` for all 609 districts,
/// worst residual 6.364e-6. `None` where the calculator lacks an income input or the statute's
/// own preconditions fail, which happens for none of the 609.
///
/// Each weighted term is multiplied by the rate here, once, so that the feed's three terms sum
/// to its total and the page never multiplies by a weight of its own.
///
/// `prior` is the district in the FY2026 model, whose three measures ride along as published.
fn capacity_of(
    record: &DistrictRecord,
    prior: Option<&project::prior_model::Prior>,
) -> Option<LocalCapacity> {
    let inputs = local_capacity::CapacityInputs {
        valuation_recent: record.valuation_three_year[0],
        valuation_three_year: record.valuation_three_year,
        agi_recent: record.agi_three_year[0],
        agi_three_year: record.agi_three_year,
        federal_median_income: record.median_income?,
        tax_returns: record.tax_returns?,
        statewide_median_income: record.statewide_median_income?,
        benchmark_ratio: record.benchmark_ratio?,
        base_cost_enrolled_adm: record.base_cost_adm(),
    };
    let r = local_capacity::local_capacity(&inputs).ok()?;
    Some(LocalCapacity {
        valuation_per_pupil: r.valuation_per_pupil,
        gross_income_per_pupil: r.gross_income_per_pupil,
        median_income_per_pupil: r.median_income_per_pupil,
        median_income: inputs.federal_median_income,
        tax_returns: inputs.tax_returns,
        income_ratio: r.income_ratio,
        capacity_rate: r.capacity_rate,
        valuation_term_per_pupil: r.valuation_per_pupil
            * local_capacity::VALUATION_WEIGHT
            * r.capacity_rate,
        gross_income_term_per_pupil: r.gross_income_per_pupil
            * local_capacity::GROSS_INCOME_WEIGHT
            * r.capacity_rate,
        median_income_term_per_pupil: r.median_income_per_pupil
            * local_capacity::MEDIAN_INCOME_WEIGHT
            * r.capacity_rate,
        per_pupil: r.per_pupil,
        prior: prior
            .filter(|p| p.capacity_per_pupil > 0.0)
            .map(|p| CapacityMeasures {
                valuation_per_pupil: p.valuation_per_pupil,
                gross_income_per_pupil: p.gross_income_per_pupil,
                median_income_per_pupil: p.median_income_per_pupil,
                base_cost_enrolled_adm: p.base_cost_enrolled_adm,
            }),
    })
}

fn regime_counterfactual(
    record: &DistrictRecord,
    taxes: Option<&Vec<PropertyTaxYear>>,
    recognized: &HashMap<String, regime_diff::Recognition>,
) -> Option<RegimeCounterfactual> {
    let base = regime_diff::ChargeOffBase::Recognized(recognized);
    let diff = regime_diff::at_fy2027(record, regime_diff::TERMINAL_MILLS, base);
    let component = diff.components.first()?;
    let recognized_share = base.ratio_for(&record.irn);

    // `regime-diff` recovers local capacity by subtraction and censors it where the minimum state
    // share binds — 138 districts. The department publishes the figure for all of them, so the
    // published one is preferred and the recovered one is the fallback. They agree to 0.46% at
    // worst across the 471 where both exist; see `crates/project/tests/finances_and_the_guarantee.rs`.
    let capacity = record.published_capacity_per_pupil.or(component.successor);

    // Rate against rate, so no denominator is involved: what the district's own effective Class I
    // rate is, against the uniform rate the charge-off would deem it able to levy.
    let mills_short = taxes
        .and_then(|years| years.last())
        .map(|y| regime_diff::TERMINAL_MILLS - y.class1_rate)
        .filter(|short| *short > 0.0005);

    Some(RegimeCounterfactual {
        charge_off_mills: regime_diff::TERMINAL_MILLS,
        charge_off_local_share: component.predecessor,
        local_capacity: capacity,
        aid_charge_off: diff.predecessor_total,
        aid_fsfp: diff.successor_total,
        difference: diff.total_difference(),
        residual: diff.residual(),
        exceeds_base_cost: component
            .predecessor
            .is_some_and(|local| local > record.base_cost_per_pupil),
        mills_short_of_charge_off: mills_short,
        recognized_share,
        reappraisal_year: regime_diff::recognized_valuation::cycle_for(&record.county)
            .map_or(0, |c| c.tax_year),
        // What the discarded base was adding, in the same per-pupil unit as the rest of the row.
        overstated_by: record.valuation_per_pupil.map(|valuation| {
            valuation * (1.0 - recognized_share) * regime_diff::TERMINAL_MILLS / 1_000.0
        }),
    })
}

/// FY2025 operating spending by function, per pupil, keyed by IRN.
fn spending_by_function() -> HashMap<String, SpendingByFunction> {
    dispersion::functions::districts()
        .into_iter()
        .map(|d| {
            (
                d.irn,
                SpendingByFunction {
                    adm: d.adm.unwrap_or(0.0),
                    operating_per_pupil: d.operating.unwrap_or(0.0),
                    classroom_instruction: d.classroom_instruction.unwrap_or(0.0),
                    nonclassroom: d.nonclassroom.unwrap_or(0.0),
                    instruction: d.instruction.unwrap_or(0.0),
                    pupil_support: d.pupil_support.unwrap_or(0.0),
                    instructional_staff_support: d.instructional_staff_support.unwrap_or(0.0),
                    general_admin: d.general_admin.unwrap_or(0.0),
                    school_admin: d.school_admin.unwrap_or(0.0),
                    operations_maintenance: d.operations_maintenance.unwrap_or(0.0),
                    pupil_transportation: d.pupil_transportation.unwrap_or(0.0),
                    other_support: d.other_support.unwrap_or(0.0),
                    food_service: d.food_service.unwrap_or(0.0),
                },
            )
        })
        .collect()
}

/// The provenance paragraph, rendered on /method and /data and carried in the panel export.
///
/// Deliberately no longer restates the years. It used to name every one of them, and it said
/// "millage is TY2023" while all 609 districts carried `tax_year: 2024` — a sentence and a column
/// cannot disagree in a way anything notices, and the sentence is the half a reader sees. Years
/// are in `series_years` now, derived, and stated once.
///
/// The district counts are derived for the same reason. The paragraph said "the 606 districts
/// every panel covers" as a literal, beside 609 everywhere else on the page, and a reader met the
/// two with nothing saying they were different populations (#571). Both are counted here, and the
/// sentence says what the smaller one is.
///
/// Plain prose, no backticks: this string is rendered into the site as text, so a code span
/// would print its own punctuation to the reader.
fn provenance(districts: &[District]) -> String {
    format!(
        "Ohio DEW TRAD State Foundation Funding Calculator (a projection, not an actual) joined \
         with the District Profile Report, the Department of Taxation's Table SD-1, and the Ohio \
         School Report Card on IRN. {joined} of the {total} districts appear in all four; the \
         rest are missing from at least one. Enrolled ADM spans three years, of which the last is \
         partly departmental estimate. Each block states the year it is measured in beside its \
         own figures; see .yidam/catalog/ for what each source can be trusted for.",
        joined = in_every_panel(districts),
        total = districts.len(),
    )
}

/// The districts every joined source reaches: a tax history, a report card and a valuation.
///
/// The same predicate `/method` counts with (`joined` in `method.astro`), which is what lets the
/// provenance sentence and the page's table state one population.
fn in_every_panel(districts: &[District]) -> usize {
    districts
        .iter()
        .filter(|d| {
            !d.property_tax.is_empty() && d.outcome.is_some() && d.valuation_per_pupil.is_some()
        })
        .count()
}

/// Assemble the bundle from the committed fixtures.
///
/// Split from `main` so the tests can assert on the document this crate actually publishes rather
/// than on its inputs. `main` was 273 lines ending in a `print!`, and a rule about what the bundle
/// carries — that every share in it is a fraction — could only be checked by a consumer parsing
/// the JSON back, which is the layer that had the bug.
pub fn build() -> Bundle {
    let profile: HashMap<String, ProfileDistrict> = dispersion::profile::districts()
        .into_iter()
        .map(|district| (district.irn.clone(), district))
        .collect();

    let records = panel();
    let outcomes = joined();
    let money = finances();
    let cpi = deflator::CpiSeries::cpi_u_june();
    let taxes = property_taxes();
    let functions = spending_by_function();

    // Which House districts each district lies in, keyed by IRN. Built once: the crosswalk is a
    // 1,085-row fixture and reading it per district would parse it 609 times.
    let mut shares: HashMap<String, Vec<HouseDistrictShare>> = HashMap::new();
    for overlap in overlaps(Chamber::House) {
        shares
            .entry(overlap.irn.clone())
            .or_default()
            .push(HouseDistrictShare {
                number: overlap.district.clone(),
                share: overlap.share,
            });
    }
    for list in shares.values_mut() {
        list.sort_by(|a, b| {
            b.share
                .partial_cmp(&a.share)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    let (national_positions, _national_medians) = dispersion::national_peers::positions();

    // Recognized valuation at TY2024, parsed once for the whole panel. The charge-off
    // counterfactual runs on this rather than on total taxable value; see `regime_counterfactual`.
    let recognized = regime_diff::recognized_valuation::from_abstract(2024);

    let casino_by_district = casino_by_district();

    // The department's own similar-district grouping, joined once. Keyed on IRN rather than on
    // name, because the typology roster is eleven years old and 28 of this panel's names are not
    // unique — a name join would be wrong twice over.
    let typology = dispersion::typology::by_irn();

    // Eligibility for the traditional EdChoice scholarship, joined once. See `Joins::designated`.
    let designated = dispersion::designated::by_district();

    // The three observed payment years, joined once. See `Joins::biennium`.
    let biennium: HashMap<String, project::biennium::Row> = project::biennium::frame()
        .into_iter()
        .map(|row| (row.total.irn.clone(), row))
        .collect();

    // The latest October's nonpublic schools, grouped once. See `Joins::nonpublic_schools`.
    let nonpublic_schools = nonpublic_schools_by_district();

    // The FY2026 model, joined once. See `Joins::prior`.
    let prior = project::prior_model::by_irn();

    let districts: Vec<District> = records
        .iter()
        .map(|record| {
            to_district(
                record,
                &Joins {
                    profile: profile.get(&record.irn),
                    outcome: outcomes.iter().find(|j| j.funding.irn == record.irn),
                    money: for_district(&money, &record.irn),
                    taxes: taxes.get(&record.irn),
                    functions: functions.get(&record.irn),
                    house_districts: shares.get(&record.irn).map_or(&[][..], Vec::as_slice),
                    national: national_positions.get(&record.irn),
                    recognized: &recognized,
                    casino: casino_by_district.get(&record.irn),
                    typology: typology.get(&record.irn),
                    biennium: biennium.get(&record.irn),
                    designated: designated.get(&record.irn),
                    nonpublic_schools: nonpublic_schools
                        .get(&record.irn)
                        .map_or(&[][..], Vec::as_slice),
                    prior: prior.get(&record.irn),
                },
            )
        })
        .collect();

    let paired: Vec<(f64, f64, f64)> = districts
        .iter()
        .filter_map(|d| {
            Some((
                d.valuation_per_pupil?,
                d.formula_aid_per_pupil,
                d.realized_aid_per_pupil,
            ))
        })
        .collect();
    let wealth: Vec<f64> = paired.iter().map(|t| t.0).collect();
    let formula: Vec<f64> = paired.iter().map(|t| t.1).collect();
    let realized: Vec<f64> = paired.iter().map(|t| t.2).collect();

    // Districts with no SD-1 row have no yield to report; a zero would drag the minimum to it.
    let yields: Vec<f64> = districts
        .iter()
        .filter_map(|d| d.millage.map(|m| m.yield_per_mill_per_pupil))
        .filter(|y| *y > 0.0)
        .collect();

    let statewide = Statewide {
        dpia_statewide_percentage: project::panel::DPIA_STATEWIDE_PERCENTAGE,
        supplemental_top_index: project::policy::Statewide::supplemental_top_index(&records)
            .unwrap_or(project::policy::PUBLISHED_SUPPLEMENTAL_TOP_INDEX),
        transportation_floor: project::transport::MINIMUM_STATE_SHARE_FY2027,
        districts: districts.len(),
        on_guarantee: districts.iter().filter(|d| d.on_guarantee()).count(),
        at_millage_floor: districts.iter().filter(|d| d.at_millage_floor()).count(),
        near_millage_floor: districts.iter().filter(|d| d.near_millage_floor()).count(),
        median_voted_millage: median_interpolated(
            districts.iter().filter_map(|d| d.voted_operating_millage),
        )
        .unwrap_or(0.0),
        median_effective_millage: median_interpolated(
            districts.iter().filter_map(|d| d.effective_class1_millage),
        )
        .unwrap_or(0.0),
        median_millage_reduction: median_interpolated(
            districts
                .iter()
                .filter_map(|d| d.millage.and_then(|m| m.cumulative_reduction)),
        )
        .unwrap_or(0.0),
        median_yield_per_mill: median_interpolated(yields.clone()).unwrap_or(0.0),
        min_yield_per_mill: yields.iter().copied().fold(f64::INFINITY, f64::min),
        max_yield_per_mill: yields.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        // On Table SD-1's own denominator, so a district's SD-1 figure is positioned against a
        // median computed the same way. The profile report's median is a different quantity.
        median_sd1_value_per_pupil: median_interpolated(
            districts
                .iter()
                .filter_map(|d| d.property_tax.last().map(|y| y.value_per_pupil))
                .filter(|v| *v > 0.0),
        )
        .unwrap_or(0.0),
        below_charge_off_rate: districts
            .iter()
            .filter(|d| {
                d.regime
                    .is_some_and(|r| r.mills_short_of_charge_off.is_some())
            })
            .count(),
        charge_off_exceeds_base_cost: districts
            .iter()
            .filter(|d| d.regime.is_some_and(|r| r.exceeds_base_cost))
            .count(),
        median_regime_difference: median_interpolated(
            districts
                .iter()
                .filter_map(|d| d.regime.and_then(|r| r.difference)),
        )
        .unwrap_or(0.0),
        districts_without_targeted_assistance: districts
            .iter()
            .filter(|d| d.categoricals.targeted_assistance <= 0.0)
            .count(),
        at_minimum_state_share: districts
            .iter()
            .filter(|d| d.at_minimum_state_share)
            .count(),
        median_valuation_per_pupil: median_interpolated(wealth.clone()).unwrap_or(0.0),
        median_operating_expenditure_per_pupil: median_interpolated(
            districts
                .iter()
                .filter_map(|d| d.operating_expenditure_per_pupil),
        )
        .unwrap_or(0.0),
        wealth_neutrality_formula: wealth_neutrality(&wealth, &formula)
            .map_or(f64::NAN, |w| w.correlation),
        wealth_neutrality_realized: wealth_neutrality(&wealth, &realized)
            .map_or(f64::NAN, |w| w.correlation),
        guarantee_total: districts.iter().map(|d| d.guarantee).sum(),
        realized_aid_total: records.iter().map(DistrictRecord::realized_aid).sum(),
        minimum_state_share: MINIMUM_STATE_SHARE,
        // The two medians targeted assistance indexes against, and the preschool sheet's
        // appropriation and factor. Restated here rather than left to the page: the district page
        // prints all four, and a page that types a statutory constant has no way to notice when
        // the constant moves. See `Statewide::targeted_assistance_median_weighted_wealth`.
        targeted_assistance_median_weighted_wealth: TA_MEDIAN_WEIGHTED_WEALTH,
        targeted_assistance_median_wealth_per_pupil: TA_MEDIAN_WEALTH_PER_PUPIL,
        // The two statewide inputs R.C. 3317.017 indexes every district against. One value per
        // workbook, repeated on every row of the calculator; the first row that carries them
        // speaks for all, and the decomposition card on the district page prints both.
        capacity_statewide_median_income: records
            .iter()
            .find_map(|r| r.statewide_median_income)
            .unwrap_or(0.0),
        capacity_benchmark_ratio: records
            .iter()
            .find_map(|r| r.benchmark_ratio)
            .unwrap_or(0.0),
        preschool_appropriation: PREK_SPED_APPROPRIATION,
        preschool_proration: PREK_SPED_PRORATION,
        preschool_total: districts
            .iter()
            .map(|d| d.preschool_special_education.total)
            .sum(),
        // Summed over the districts in the feed, not over the 660-body panel behind it. The
        // page cannot then disagree with the feed about which districts are in the total, and
        // the population matches every other statewide figure here.
        finances: statewide_finances(&districts),
        outcomes: outcome_statewide(&outcomes),
    };

    let policies = checkpoint_policies();
    let checkpoints: Vec<Checkpoint> = policies
        .iter()
        .map(|(label, policy, shape)| {
            let effect = simulate(&records, policy);
            // The same comparison a second time, through `scenario-delta`, which counts what
            // happens to the *guarantee population* — held throughout, lifted off, pushed on —
            // and which `simulate` does not. A test asserts the two agree on the counts they
            // share, so two implementations of one comparison cannot drift apart unnoticed.
            let reach = ScenarioDelta::between(&records, &Policy::current_law(), policy)
                .total()
                .reach;
            Checkpoint {
                label: (*label).to_string(),
                policy: *shape,
                cost: effect.cost(),
                realized_aid: effect.policy.realized_aid,
                gainers: effect.gainers(),
                losers: effect.losers(),
                unmoved: effect.unmoved(),
                held_throughout: reach.held_throughout,
                lifted_off: reach.lifted_off,
                pushed_on: reach.pushed_on,
                on_guarantee: effect.policy.on_guarantee,
                // The rest of `Totals`. Exporting the whole of what the page renders costs three
                // numbers already computed and closes the gap between what it shows and what it
                // has proved.
                at_minimum_state_share: effect.policy.at_minimum_state_share,
                guarantee: effect.policy.guarantee,
                formula_aid: effect.policy.formula_aid,
                transportation: effect.policy.transportation,
            }
        })
        .collect();

    // One method for the whole feed. A page that let the reader pick between damped and undamped
    // would be offering a choice whose consequences it has no basis to explain — three
    // observations per district cannot say which is right.
    let method = Method::Shrunk {
        rate: 0.0,
        damping: DEFAULT_DAMPING,
        weight: DEFAULT_SHRINK_WEIGHT,
        // Filled in per district by `DistrictRecord::projection_method`: the rate a district is
        // shrunk toward is its own, and the feed chooses a method once.
        toward: 0.0,
    };
    let prior = enrollment_growth_prior(&records, ONE_SIGMA);
    let projection = Projection {
        base_year: HISTORY_YEARS[HISTORY_YEARS.len() - 1].0,
        horizon: HORIZON.0,
        method: method.label().to_string(),
        damping: DEFAULT_DAMPING,
        shrink_weight: DEFAULT_SHRINK_WEIGHT,
        sigma: prior.sigma,
        z: prior.z,
        prior_source: prior.source.to_string(),
        statute_ends: project::statute::LAST_STATUTORY_YEAR.0,
        // Published beside the projection rather than folded into it. The two columns are the
        // same forecasts summed two ways and the two rows are two populations of them; the
        // decision record is `the-bias-published-beside-the-point`, and the reason none of it
        // corrects the point is `the-widening-rule`.
        bias: project::backtest::bias_profile(
            project::backtest::DEEPEST_HORIZON,
            *project::backtest::PANEL_YEARS
                .last()
                .expect("the panel names its years"),
        )
        .into_iter()
        .map(|d| ProjectionBias {
            horizon: d.horizon,
            mean_district: d.across_it.mean_district,
            total: d.across_it.total,
            mean_district_pre_closure: d.before_the_closure.map(|b| b.mean_district),
            total_pre_closure: d.before_the_closure.map(|b| b.total),
        })
        .collect(),
        checkpoints: forecast_years()
            .into_iter()
            .map(|(label, index, year)| {
                let (_, policy, shape) = &policies[index];
                let effect = forecast(&records, policy, year, method, prior);
                ForecastCheckpoint {
                    label: label.to_string(),
                    policy: *shape,
                    fiscal_year: year.0,
                    realized_aid: effect.realized_aid,
                    low: effect.low,
                    high: effect.high,
                    adm: effect.adm,
                    on_guarantee: effect.on_guarantee,
                }
            })
            .collect(),
    };

    let history = history();
    let appropriations = appropriation_block();
    // Bound rather than called twice apiece: each reparses the MR-81 archive from scratch, and
    // both are wanted again below in `series_years`.
    let meal_program = meal_program();
    let casino = casino_statewide();

    // Every year either axis carries, and the subset of them the index can reach. Both are
    // published: the difference is the answer to "which years cannot be shown in real terms",
    // and it is three — FY1998, FY1999 and FY2027, the ends of the appropriations series.
    // Built before `series_years`, which reads the nonpublic support block's year off it.
    let funding_units = funding_units(&districts, &statewide);

    let wanted = deflator_years(&districts, &history, &appropriations);
    let covered: Vec<(u16, f64)> = wanted
        .iter()
        .filter_map(|&year| cpi.point(FiscalYear(year)).map(|point| (year, point.index)))
        .collect();

    Bundle {
        national: national(),
        history: history.clone(),
        appropriation_lines: appropriation_lines(),
        appropriations: appropriations.clone(),
        meal_program: meal_program.clone(),
        casino: casino.clone(),
        house_districts: house_district_block(&records, Chamber::House),
        senate_districts: house_district_block(&records, Chamber::Senate),
        contract_version: CONTRACT_VERSION.to_string(),
        provenance: provenance(&districts),
        fiscal_year: MODEL_YEAR.0,
        series_years: series_years(
            &districts,
            &history,
            &appropriations,
            &meal_program,
            &casino,
            &funding_units,
        ),
        statewide,
        funding_units: Some(funding_units),
        checkpoints,
        drafts: draft_export(),
        projection: Some(projection),
        deflator: Some(Deflator {
            label: cpi.label().to_string(),
            // The union of both axes rather than the financial panel alone. The history block
            // spans FY2009-FY2022 and CPI-U rose 37% across it, so a page showing that gap in
            // nominal dollars would report a widening that is partly just money getting smaller.
            // A deflator that covers only part of what the feed carries is the failure mode where
            // the page silently falls back to nominal for the years it cannot convert.
            points: covered.clone(),
            // The years asked for and not answered, kept rather than dropped. `filter_map` used
            // to discard them here, which made an index three years short of the feed
            // indistinguishable from one covering it exactly.
            uncovered: wanted
                .iter()
                .copied()
                .filter(|year| !covered.iter().any(|(covered, _)| covered == year))
                .collect(),
        }),
        districts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_card_fixture_and_year_agree() {
        /*
         * The label and the file it labels, held together.
         *
         * `2024-25` used to be a string literal in an Astro `<meta>` description, and the year
         * before that it was a different string literal in the same place. Nothing connected
         * either to the download it described, so replacing the fixture would have left the page
         * confidently naming the wrong school year — and a regenerated constant produces no diff,
         * which is the failure `edfund_connect::index`'s node count had when it was the literal
         * `58`.
         *
         * `2024-25` -> `2425` is the department's own filename convention.
         */
        let compact: String = REPORT_CARD_YEAR.split('-').collect();
        assert_eq!(compact.len(), 6, "a school year is `YYYY-YY`");
        let short = format!("{}{}", &compact[2..4], &compact[4..6]);
        assert!(
            REPORT_CARD_FIXTURE.contains(&short),
            "REPORT_CARD_YEAR is {REPORT_CARD_YEAR}, so the fixture should carry `{short}`, and \
             it is {REPORT_CARD_FIXTURE}"
        );
    }

    #[test]
    fn the_spending_year_is_the_later_half_of_the_report_card_year() {
        /*
         * One download, two reckonings: attainment for the 2024-25 school year and operating
         * expenditure for FY2025. They are the same period and they are not the same label, and
         * the relationship between them is the thing worth pinning — if the report card moves on,
         * both constants move together or the pair is wrong.
         */
        let ends_in: u16 = REPORT_CARD_YEAR[..4]
            .parse::<u16>()
            .expect("a leading year")
            + 1;
        assert_eq!(REPORT_CARD_SPENDING_YEAR, ends_in);
    }

    #[test]
    fn the_meal_program_is_keyed_by_the_fiscal_year_its_october_falls_in() {
        /*
         * MR-81 counts an October, and the panel's year is that October's calendar year. The feed
         * prints every year as `FY`, so the conversion happens here or every label on the card is
         * a year early — which it was until #705. The waiver Octobers are the check a reader can
         * make without the source: USDA's nationwide waivers covered the 2020-21 and 2021-22
         * school years, which are FY2021 and FY2022.
         */
        let feed: Vec<u16> = meal_program().iter().map(|m| m.fiscal_year).collect();
        let octobers: Vec<u16> = poverty_share_by_year().keys().copied().collect();
        assert_eq!(feed.len(), octobers.len());
        for (fiscal, october) in feed.iter().zip(&octobers) {
            assert_eq!(*fiscal, october + 1, "October {october}");
        }
        let waived: Vec<u16> = meal_program()
            .iter()
            .filter(|m| !m.comparable)
            .map(|m| m.fiscal_year)
            .collect();
        assert_eq!(waived, [2021, 2022]);
    }

    /// The provenance sentence counts its own populations (#571).
    ///
    /// It said "606" as a literal, beside a model of 609; the count is derived now, and this pins
    /// that it is the count and that the sentence names the whole model beside it.
    #[test]
    fn provenance_states_both_district_counts_it_derives() {
        let bundle = super::build();
        let joined = in_every_panel(&bundle.districts);
        assert!(joined > 0 && joined < bundle.districts.len());
        let expected = format!("{joined} of the {} districts", bundle.districts.len());
        assert!(
            bundle.provenance.contains(&expected),
            "provenance should say `{expected}`: {}",
            bundle.provenance
        );
    }

    #[test]
    fn a_one_year_span_is_not_written_as_a_range() {
        // `FY2025-FY2025` tells a reader there is a span to think about when there is not.
        assert_eq!(label_span(2025, 2025, "FY"), "FY2025");
        assert_eq!(label_span(2020, 2025, "FY"), "FY2020-FY2025");
        assert_eq!(label_span(2024, 2024, ""), "2024");
    }

    /// Every share this bundle publishes is a fraction.
    ///
    /// The rule was true of all but three fields and enforced by nothing, so the three that broke
    /// it broke it silently: the report card publishes 0 to 100, `main` passed those straight
    /// through, and `outcome.economically_disadvantaged` sat in the same document as
    /// `District::economically_disadvantaged` 100× apart under the same name. A consumer reading
    /// the wrong one got a plausible number, and a percentage through a helper expecting a
    /// fraction rendered `10000%` rather than failing.
    ///
    /// So the rule is a test rather than a convention. A share arriving from a new source on a
    /// percentage scale now fails here, at the point it is added, naming the field.
    #[test]
    fn share_fields_are_fractions() {
        let bundle = super::build();

        let mut offenders: Vec<String> = Vec::new();
        let mut check = |name: &str, irn: &str, value: Option<f64>| {
            if let Some(v) = value {
                if !(0.0..=1.0).contains(&v) {
                    offenders.push(format!("{name} = {v} for IRN {irn}"));
                }
            }
        };

        for d in &bundle.districts {
            check(
                "economically_disadvantaged",
                &d.irn,
                d.economically_disadvantaged,
            );
            check("dpia.percentage", &d.irn, Some(d.dpia.percentage));
            for year in &d.biennium.observed {
                check("biennium.observed.state_share", &d.irn, year.state_share);
            }
            if let Some(r) = &d.regime {
                check("regime.recognized_share", &d.irn, Some(r.recognized_share));
            }
            check(
                "transportation.effective_state_share",
                &d.irn,
                Some(d.transportation.effective_state_share),
            );
            if let Some(o) = &d.outcome {
                check(
                    "outcome.economically_disadvantaged",
                    &d.irn,
                    o.economically_disadvantaged,
                );
                check("outcome.english_learner", &d.irn, o.english_learner);
                check(
                    "outcome.students_with_disabilities",
                    &d.irn,
                    o.students_with_disabilities,
                );
            }
            if let Some(n) = &d.national {
                check("national.local_share", &d.irn, Some(n.local_share));
                check(
                    "national.local_share_percentile",
                    &d.irn,
                    Some(n.local_share_percentile),
                );
                check(
                    "national.revenue_per_pupil_percentile",
                    &d.irn,
                    Some(n.revenue_per_pupil_percentile),
                );
                check(
                    "national.spending_per_pupil_percentile",
                    &d.irn,
                    Some(n.spending_per_pupil_percentile),
                );
            }
        }

        assert!(
            offenders.is_empty(),
            "{} share field(s) outside 0..=1, so the bundle publishes two scales under one \
             convention. Divide at the seam in `to_district`, as the report-card shares are, \
             and bump CONTRACT_VERSION:\n  {}",
            offenders.len(),
            offenders
                .iter()
                .take(10)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n  ")
        );
    }

    /// The three the rule was written for, at the value that exposed it.
    ///
    /// 31 districts publish exactly 100% economically disadvantaged in the profile report, which
    /// is the value that made the mismatch visible on the site: as a fraction that is `1.0`, and
    /// as the report card's percentage it was `100.0`. Both are in this bundle under the same
    /// name, and this pins which is which.
    #[test]
    fn report_card_shares_are_converted() {
        let bundle = super::build();
        let with_outcome: Vec<_> = bundle
            .districts
            .iter()
            .filter_map(|d| d.outcome.as_ref())
            .collect();
        assert!(
            with_outcome.len() > 500,
            "the report card covers most districts"
        );

        let disadvantaged: Vec<f64> = with_outcome
            .iter()
            .filter_map(|o| o.economically_disadvantaged)
            .collect();
        let max = disadvantaged.iter().copied().fold(f64::MIN, f64::max);
        // Districts genuinely reach the ceiling, so the top of the range is 1.0 and not merely
        // "below 1.0" — a conversion that quietly clamped would pass a laxer assertion.
        assert!((max - 1.0).abs() < 1e-9, "the ceiling is 1.0, not {max}");
        assert!(
            disadvantaged.iter().any(|v| *v > 0.5),
            "the scale is not divided twice"
        );
    }
}
