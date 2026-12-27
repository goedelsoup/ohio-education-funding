/**
 * The corpus-to-crate cross-check, and the gate broken on purpose in each position it can fail in.
 *
 * # Why the mutations are half this file
 *
 * #131 asks for it, and #125 is why. Sixteen checks in this repository were green against the
 * defect they were written for — including two that made `//:generated` unfalsifiable — and **every
 * one was found by mutation rather than by reading**. A check that has only ever seen correct input
 * has not been shown to reject anything.
 *
 * So each `DiscrepancyKind` below is produced deliberately, from a node that is correct except in
 * that one position, and asserted to be the *only* thing reported. `crossCheck` is pure over its
 * two arguments so that this is possible without touching the corpus on disk.
 *
 * # And why the real corpus is checked too
 *
 * Because a mutation suite passing over synthetic input proves the checker works and says nothing
 * about whether it is pointed at anything. The first assertion runs it over all 135 nodes and the
 * committed manifest, and the two coverage floors below stop the answer from being "nothing is
 * bound, so nothing disagrees".
 */

import { expect, test } from "vitest";

import { loadCorpus, type Node } from "../../src/lib/corpus.ts";
import {
  claimTags,
  crossCheck,
  flatten,
  loadFigureManifest,
  numerals,
  READS_CONTRACT,
  type Discrepancy,
  type DiscrepancyKind,
  type Manifest,
} from "../../src/lib/corpusFigures.ts";

const corpus = loadCorpus();
const manifest = loadFigureManifest();
const bindings = corpus.nodes.flatMap((node) => node.figures);

test("every bound figure in the corpus agrees with the crate it cites", () => {
  const found = crossCheck(corpus.nodes, manifest);
  expect(
    found.map((entry) => `[${entry.kind}] ${entry.node} — ${entry.message}`),
    "the corpus and crates/figures.json have come apart",
  ).toEqual([]);
});

/**
 * The coverage floor, set at the value rather than below it.
 *
 * A ratchet whose floor sits under the current count cannot ratchet: it permits exactly as much
 * regression as the slack it was given. These are the counts today, and the only edit they admit is
 * upward. Raise them in the same commit that adds a binding.
 *
 * The figure count is not the interesting one — `uncited-figure` already makes an unbound export a
 * failure, so the manifest cannot grow without the corpus. The binding count is: it is what stops a
 * node from dropping a `figures:` entry to make a red gate green.
 *
 * # It had drifted five under, which is the failure this comment describes
 *
 * The floor read 383 against 388 actual — five bindings of permitted regression, arrived at by
 * raising the *declared* number rather than re-counting. The same slip then propagated: the branch
 * that found it added eighteen bindings and reached 401 from 383, when the count was 406. Both
 * numbers below are re-counted rather than derived, and adding to a floor is how it goes wrong.
 *
 * The obvious next question — whether the repository's other floors had drifted the same way — was
 * asked and the answer is no. There are two more in `web/tests/`, and both are *deliberately* below
 * their measured value with a stated reason: `legislationCoverage`'s `COVERAGE_FLOOR` is 0.71
 * against 0.7148, rounded down because it tracks a share that only rises, and `links`'
 * `EMITTED_FLOOR` is 25 against 27, loose on purpose because "pinning it exactly would make the
 * test fail on a correct change". Neither is a count of a committed artefact. On the Rust side
 * every `FLOOR`/`MINIMUM` is a statutory parameter — the twenty-mill floor, the staffing minima —
 * and the one test-side floor is derived rather than typed.
 *
 * So this was the repository's only hand-maintained exact ratchet, which is why it was the one
 * that drifted. A floor that must equal its count needs re-counting; a floor that only guards
 * against vacuity does not.
 *
 * Both numbers were re-counted again at 415/53 when `accountability-regime/ohio-report-card`
 * became the fifty-third carrier, and at 423/54 when
 * `intervention/academic-distress-commission` became the fifty-fourth. 425 at the
 * pre-1982 joint vocational term, with no new carrier. 448/58 when the
 * building report card got its first reader: `accountability-regime/essa` became the
 * fifty-fifth carrier, the two `school/` nodes it settles the fifty-sixth and fifty-seventh,
 * and `intervention/more-rigorous-interventions` the fifty-eighth. 456/59 when the LSC
 * greenbooks got theirs and `funding-regime/bridge-formula` became the fifty-ninth. 462/61 when
 * the scholarship award formula was read off the statute the corpus already held, and 468/61
 * when four parameters got their pre-FY2026 series out of the greenbooks, 470/61 at the
 * executive order the guarantee's base is defined to reach past, and 479/61 when targeted
 * assistance's rates were read back as the millage LSC has always written them in, and 483/62
 * when the fifteen categorical weights turned out to be the previous regime's dollar schedules
 * divided by a base cost — `english-learner-category-multiples` the sixty-second carrier — and
 * 487/62 at the two supplements' own history, with no new carrier, and 492/62 when the F-33
 * panel's numerator was published beside the quotient the corpus had been carrying alone, and
 * 496/62 when parity aid turned out to be what targeted assistance succeeded, and 499/62 at the
 * transportation proration that was an appropriation rather than a dial, and 500/63 when
 * `litigation/cincinnati-v-walter-1979` became the sixty-third carrier — the first `litigation`
 * node to bind anything, and it binds a count of words in an opinion — and 507/63 when Table
 * SD-1's two taxes-charged columns turned out to be a joint vocational membership list, which
 * disconfirmed the term the twenty-mill floor's anomaly had been attributed to — and 517/64 when
 * `education-agency/eastland-fairfield-ctc` became the sixty-fourth carrier, three of its four
 * unpopulated fields having been committed the whole time — and 523/64 when the relief cliff was
 * read against the fund the five-year forecasts actually report, and left no trace in it.
 *
 * # And then it drifted again, by a hundred and sixty-nine
 *
 * Re-counted at **705/72** when the transportation proration factors got their appropriations, and
 * the floor was sitting at 523/64 against 692/72 before that branch added a line. So eight
 * carriers and a hundred and sixty-nine bindings had arrived without the ratchet moving, which is
 * the same failure the section above describes and a larger instance of it. The narrative list
 * stops here: a running commentary on a number is what let the number go unchecked, and both
 * values below are now recomputed the way the test computes them — `loadCorpus().nodes` flattened
 * over `figures`, and the nodes with a non-empty one — rather than incremented.
 *
 * Recomputed the same way at **750/75** when the two scholarship workbooks on the department's own
 * pages were extracted: `program/cleveland-scholarship` is the seventy-fifth carrier, binding the
 * twelve-year identity that showed its renewal column was a roll-forward.
 *
 * Recomputed again at **754/75** when the designated list's six criteria sheets were extracted.
 * No new carrier: all four bindings land on `program/edchoice-scholarship`, which the same
 * workbook had already made a carrier. A count of carriers is a count of subjects, and this added
 * depth to one rather than a new one.
 *
 * Recomputed at **756/75** when the one designated-list column that is read rather than derived was
 * dated. Both bindings land on `program/edchoice-scholarship` again, and both measure the same
 * thing from opposite ends: how many designations rest on that column, and how many buildings it
 * flags on a commission that had already ceased to exist. A binding that bounds what a defect is
 * worth is as much a binding as one that reports a quantity.
 *
 * Recomputed at **804/75** when `scenario/guarantee-phase-out` was restated against the model that
 * contains `[K]`. The largest single move this ratchet has taken, and no new carrier: 48 bindings
 * land on nodes that already had some. They are all **deltas** — savings, reaches, incidence,
 * marginal costs — and that is the reason for the size of the jump. Every level on that node was
 * bound and not one of its differences was, so its three savings tables went stale under two
 * calculator changes while this file stayed green. A ratchet counting levels is not a ratchet.
 *
 * Recomputed at **808/75** when the second of those two changes was identified by bisect. The
 * four new bindings are the foundation-aid half of the same base cost sweep whose total was bound
 * at 804, and they exist because binding a net is not binding its terms: the total had absorbed
 * `+$11.2M` of categorical scaling from 2026-08-09 and `-$5.0M` of backstop clawback from
 * 2026-09-18, and reads within $6.3M of a figure that predates both. A ratchet counting nets is
 * not a ratchet either.
 *
 * Recomputed at **820/75** when the local capacity measure's denominator was run over the three
 * pupil counts the plan itself uses. No new carrier: all twelve land on
 * `formula-component/fsfp-local-capacity-measure`, which is where the question belongs. Two of them
 * are a *loss* and a *count of losers* — the second sign of a divergence whose first sign is the
 * only one a re-basing argument tends to price.
 *
 * Recomputed at **839/75** when `project::margin` priced what the formula pays a district *to do*.
 * Eleven of those nineteen are that work; the other **eight had arrived without the floor moving**,
 * so the drift this section keeps describing had happened again, smaller, between 820 and here.
 * Recompute, never increment — that is the whole instruction and it is the second time it has been
 * ignored in this file's own history.
 *
 * No new carrier: the eleven land on five nodes that all had bindings already — the guarantee, the
 * local capacity measure, the twenty-mill floor, the open-enrolment clawback and the enrolment
 * supplements. They are **margins** rather than levels or deltas, which is a third thing this
 * ratchet had none of: every one of those five nodes stated what its mechanism pays and none stated
 * what it pays for one more of anything. A node can bind every level, every difference between two
 * levels, and still not have bound a slope.
 *
 * Recomputed at **843/76** when R.C. 3317.011's staffing floors were priced. All four are the new
 * work and nothing had drifted in between, which is the first time that has been true here — the
 * recount is still the instruction and it is now also a check that the last one held.
 *
 * The seventy-sixth carrier is `formula-component/fsfp-base-cost-calculation`, and what it had
 * been carrying is the reason to note it: the node had stated the staffing floors' distributional
 * consequence since it was written, on a think-tank's account and as an inference, with **no
 * `figures:` block at all**. A node can be the corpus's account of a mechanism and have nothing
 * in it that any crate checks.
 *
 * Recomputed at **844/76** when the refresh runner's incidence column was made to state its own
 * population. One binding, no new carrier, and the number it binds was already bound in the same
 * node — the point being that a figure written twice and bound once is the shape #393 reported,
 * and this ratchet counts the writings rather than the numbers.
 *
 * Recomputed at **850/76** when that same runner's incidence table was recomputed at the floor its
 * own horizon runs under. Six bindings, no new carrier, and all six are figures that **could not**
 * have been bound before: the run lived in `examples/`, which no gate reaches, and that is how it
 * went on flooring an FY2026-FY2027 question at the FY2022 5% minimum. Four of the six are the
 * band that straddles the floor — a gradient the published table had reported as a binary, because
 * its sample points fell either side of it. A ratchet cannot count what the corpus quotes out of an
 * unreachable target, and an example is an unreachable target.
 *
 * Recomputed at **860/76** when the enrollment projection's own linearity was measured. Ten
 * bindings, no new carrier, and all ten land on `metric/enrolled-adm`, which had bound the FY2032
 * band and nothing about how the band is *formed*. Six of the ten are a **term** — what one of two
 * competing approximations is worth on its own — which is a fourth thing this ratchet had none of.
 * A node can bind a level, a difference, a slope, and still not have bound either half of an
 * approximation whose halves point opposite ways.
 *
 * Recomputed at **865/76** when the guarantee's size curve was finished. Five bindings, no new
 * carrier, and three of them land on `formula-component/fsfp-targeted-assistance` — a node that
 * had bound its two medians, its two rate changes and its inherited threshold, and nothing about
 * **what its own index is a measurement of**. The slope that answers that is the fifth kind this
 * ratchet had none of: a node can bind every level its mechanism pays, every difference between
 * two of them, a slope, and both halves of an approximation, and still have bound nothing about
 * whether the quantity it names is the quantity it reads.
 *
 * Recomputed at **873/76** when a rolling anchor for the guarantee was priced. Eight bindings, no
 * new carrier, all on `formula-component/temporary-transitional-aid-guarantee` — a node that had
 * bound what the instrument pays, who it pays and what the marginal pupil is worth to them, and
 * nothing about **what the obvious alternative to it costs**. That is the sixth kind: a node can
 * bind every property of the rule in force and have bound nothing about the rule a reader would
 * reach for next, and a priced alternative quoted only in prose goes stale exactly as the savings
 * table on `scenario/guarantee-phase-out` did.
 *
 * Two of the eight are a **non-difference** — the held share at 26.81% against 26.94%, which is
 * the finding precisely because it does not move. A ratchet that counts bindings of quantities
 * that changed would not have asked for it.
 *
 * Recomputed at **890/78** when six years of the joint vocational districts' payment reports
 * were extracted — seven more figures on one more node. Before that, **883/77** when the
 * community school equity supplement was extracted. Seven
 * bindings and the seventy-seventh carrier —
 * `formula-component/fsfp-community-school-equity-supplement`, the first node in the corpus whose
 * figures are computed over a population that is **not** the 609-district panel. Every binding
 * above this line is a district or a statewide total over districts; these are 355 community and
 * STEM schools, and no district appears in any of them.
 *
 * That is the seventh kind, and it is a gap in the ratchet's *reach* rather than in a node's
 * coverage: a corpus can bind every property of every mechanism it models and still be silent
 * about a payment made to somebody it does not model. Nothing here could have counted that,
 * because the manifest had no figure whose inputs were not the panel.
 *
 * Recomputed at **922/78** when who each anchor rule reaches outside the enrollment cluster was
 * cut by wealth and by poverty. Twenty-one bindings, no new carrier, all on
 * `formula-component/temporary-transitional-aid-guarantee` again — a node that had bound what
 * the alternative rules cost and who they hold, and nothing about **who the money reaches**.
 * Every one of the twenty-one is a difference between two runs, on the wide measure, cut into
 * fifths: a gradient is a delta, and eight of the twenty-one are a sign the manifest cannot hold,
 * pinned as magnitudes with the direction in the key.
 *
 * Three of the twenty-one had already drifted in before this was measured: the floor read 898
 * against an actual 901. Recounted, not incremented.
 *
 * Recomputed at **960/78** when the multivariate partition #396 asked about was run once and
 * declined. Thirty-eight bindings, no new carrier, all on
 * `formula-component/temporary-transitional-aid-guarantee` a third time. Twenty-nine are a cut
 * the reader can reproduce with a sort — the guarantee's reach among the districts that lost
 * pupils, by wealth fifth, and the cluster's siblings outside it. The other nine are the
 * **ceilings a fitted partition reached**, which is a kind this ratchet had not held: a negative
 * result. "A k-means finds the cluster at no k" is a sentence until the most any run scored is
 * a bound figure a gate re-computes; bound, it is a claim that fails the day a panel refresh
 * makes it false. Measured with this test's own expression: 922 stated, 922 actual, 960 after.
 *
 * **The floor was three under when this was written** — 873 stated against 876 actual. It has
 * drifted before and the comment says so; both assertions are `toBeGreaterThanOrEqual`, so a stale
 * floor passes silently and forever. The narrative above is a record of re-counting only if each
 * entry was actually measured. Re-measure with the expressions the test itself uses rather than
 * adding your own count to the last stated one.
 *
 * The corrected node is the one not counted here. `fsfp-base-cost-calculation` was the
 * seventy-sixth carrier two recounts ago for the staffing floors, and the claim it added then —
 * that the residual half of this shape "is not size" — is the claim this work overturns. It gains
 * prose and no binding, because what changed is a conclusion rather than a figure. A ratchet that
 * counts bindings cannot see a wrong sentence, which is the standing limitation of it.
 *
 * Recomputed at **963/78** when #408 opened the profile report's personnel block and found one
 * count. Three bindings, no new carrier, on `formula-component/fsfp-base-cost-calculation` — the
 * node that carries the staffing floors — for the one floor a published count can be set
 * against: how many districts employ fewer administrators than the section funds, and the median
 * employed-to-funded multiple either side of the 1,500 ADM threshold. The finding the bindings
 * cannot hold is the negative one, that six of the seven floors meet no column at all; the
 * dispersion crate asserts that on the extract's header instead. Measured with this test's own
 * expressions: 960 stated, 960 actual, 963 after.
 *
 * Recomputed at **898/78** when every bound in the modelled formula was censused for #410. Eight
 * bindings, no new carrier: five on the regime node, which had bound one figure before, and three
 * on the clawback node, one of them a second phrase against a key it already bound. The figure the
 * census exists for is a count of zero — reachable bounds reached by nobody — and a zero cannot be
 * bound, so the claim that matters most here is the one the ratchet cannot see; the crate test
 * asserts it instead.
 *
 * Recomputed at **978/78** when #435 joined the size-term counterfactuals to the enrollment
 * cluster's siblings. Fifteen bindings, no new carrier, all on the guarantee node: the pair's
 * reach statewide and on the 64, the per-pupil worth either side of the cluster boundary, the
 * band-for-band prediction that says size rather than decline is what catches them, and the
 * profile of the 29 the terms leave. The claim the ratchet cannot hold is again a negative and
 * again the load-bearing one — that a component larger than a district's distance from the floor
 * is not the component that pays it — which the crate test states beside the counts.
 *
 * Recounted at **998/78** when #436 priced the same node's seven decline responses on the
 * siblings as well as on the cluster. Twenty bindings, again no new carrier. Two of them are
 * **zero** — a prior-year ratchet moves no cluster district, a dated phase-down moves no sibling
 * — and a zero is the one value this ratchet protects badly, because a binding that computed the
 * wrong quantity and got zero anyway reads the same as one that is right. The crate test carries
 * what the manifest cannot: that no district of either blind population moves by so much as a
 * cent, which is a statement about 89 and 64 arms rather than about a sum.
 *
 * Recounted at **1046/78** when #431 and #445 published the projection's bias beside it.
 * Twelve bindings on one node, and the shape of them is the reason the count moved so far in one change:
 * a curve owes three figures per line — where it starts, where it ends, and its worst departure
 * from the reference — and there are four lines here, over two populations. Four of the ten name
 * a value some other binding already names, because every line runs monotonically away from zero
 * and so each one's worst departure *is* its last point. That duplication is not slack in the
 * rule; it is the rule's answer being interesting. A line that turned back would make those four
 * different numbers, and the binding that would have caught it is the one that looks redundant
 * today. The last two are not endpoints at all: the node projects a six-year leg to FY2032 and
 * had been stating that horizon's bias in prose, in the decision record, unpinned — which is the
 * defect the whole change exists to remove, one artifact short of the artifacts it was fixing.
 *
 * Recounted at **1001/78** when #442 drew #417's four-number table as the two clouds it was found
 * by. Three bindings, no new carrier, and all three were already *written* — the prose on the
 * targeted assistance node has stated both slopes and both r-squareds since #417 and bound one of
 * the four. That is the gap worth naming: a sentence can state four numbers, carry `[verified]`,
 * and have a quarter of it checked, and nothing about the node looks any different. What closed
 * it was needing them for a chart, because the chart prints them and a printed number has to be
 * pinned — the endpoint rule reaching backwards into prose that was already there.
  *
 * Recounted at **1063/78** when the district fan was given the level its own band is centred on.
 * One binding is that work — the mean district's bias at six years across the closure, the horizon
 * the fan ends on, which was the only one of the four six-year figures the manifest did not carry
 * — and **sixteen had arrived without the floor moving**, against 1046 declared. So the drift the
 * sections above keep describing has happened a fourth time, and the instruction they keep giving
 * is still the one that was not followed: recompute, never increment.
 *
 * No new carrier. The binding lands on `scenario/guarantee-phase-out`, which already stated the
 * pre-closure figure at the same six years and bound it, and the reason to add its twin is the
 * populations rather than the horizon: the two differ by a factor of two where the fan ends, so a
 * node that bound one of them had bound the half a reader would have to know was a choice.
 *
 * Recounted at **1076/78** when the career-technical planning districts' membership was
 * extracted. Four bindings, no new carrier, all on `parameter/career-technical-category-multiples`
 * — and again the floor had drifted, 1072 actual against 1063 declared, so nine arrived without
 * it moving. Recomputed with this test's own expression rather than added to the last number.
 *
 * Three of the four are a population the panel does not carry, and the fourth is why they are
 * worth binding: 36.4% of the members are community and STEM schools, 4.75% of the enrolment,
 * and 277 of the 347 report none at all. A share of members and a share of pupils that far apart
 * is a claim each number alone would misstate, and prose stating both had been carrying it.
 *
 * Recomputed at **1112/80** when the department's October count of chartered nonpublic enrolment
 * got a connector. No node joined: `program/auxiliary-services` was already a carrier, and the
 * seven net bindings are the denominator R.C. 3317.024(E)(2)(d) names replacing the landscape
 * sheet a year early that stood in for it — twelve figures where five had been, with the
 * reproduced $913.10 rate and the school counts of three consecutive Octobers among them. The
 * pair was exact this time: 1105 declared against 1105 actual, the first recount in four not to
 * find drift under the ratchet.
 *
 * Recomputed at **1105/80** when Category 3 of the department's budget got its first reader.
 * `program/auxiliary-services` is the seventy-ninth carrier and
 * `program/nonpublic-administrative-cost-reimbursement` the eightieth — the first two nodes in
 * this corpus for state money reaching private schooling that is not a scholarship, a quarter of
 * a billion dollars a year across three appropriation lines committed since the 2006 catalog
 * edition. Twenty-six of the twenty-nine are theirs, and the other three are the drift again:
 * 1079 actual against 1076 declared. Third recount in a row to find the floor under its count,
 * which is what a hand-maintained exact ratchet does and why both numbers here are read off this
 * test's own expressions rather than added to the last pair.
 *
 * Recomputed at **1114/80** when Table 5 of the FY2026-27 redbook was bound. No new carrier, and
 * both bindings land on `program/edchoice-expansion`, which had eight already. They are the two
 * ends of one table — the largest programme's estimated FY2027 payments and the channel's — and
 * what makes them worth binding is that they are the only committed statement of this channel by
 * programme and fiscal period, in a document that says in terms it allocates no amount to any
 * individual programme.
 *
 * Recomputed at **1125/80** when the Jon Peterson programme's own annual report was extracted.
 * `program/jon-peterson-special-needs` had three bindings and has nine; no new carrier. Two of
 * the six are the levels a three-year series is worth holding (FY2023 and FY2024 participation),
 * and the other four are things that only exist because there is more than one year: the first
 * published year-on-year change, the two expenditure totals summed from charts the editions do
 * not total, and the gap between the department's provider count and LSC's for the one fiscal
 * year both publishers describe.
 *
 * Recomputed at **1119/80** when the designated list became three editions.
 * `program/traditional-edchoice-scholarship` had ten bindings and has fifteen; no new carrier.
 * Four of the five are *differences* rather than levels — the entrants of each transition, the
 * entries through the academic-distress route (0) and the departures through it (1) — which is
 * what the node was short of, since a node that binds every level and no difference holds
 * nothing that can go stale when the thing it describes moves.
 *
 * Recomputed at **1137/80** when the third reading of Section 265.225 was priced. No new carrier:
 * all eight land on `scenario/guarantee-phase-out`, which had sixty-six. Ten more had arrived since
 * the last recompute without the ratchet moving — the fourth recount running to find the floor
 * under the count, and the reason both numbers here are read off this test's own expressions. Six
 * of the eight are the reading the node used to carry as `[open]`: the saving under each of the
 * three guarantee rules, the range across them, the districts cut, and the guarantee that turns
 * out to be sitting inside the FY2021 funding base. The other two are what makes it a second
 * amendment rather than a variant of the first — what recomputing the base saves with the
 * guarantee left entirely alone, and the population that still draws the supplement afterwards.
 *
 * Recomputed at **1176/82** when the five metrics without a `series` were given one (#524). All
 * thirty-nine bind `field: series`; the two new carriers are `metric/effective-operating-millage`
 * and `metric/state-share-percentage`, which had bound nothing before.
 *
 * Recomputed at **1189/82** when the auxiliary services rate was paired with every rate LSC
 * printed for it (#758). Twelve bindings, no new carrier, all on `program/auxiliary-services`:
 * four quotients that reproduce a published rate, two that are the readings which do not, the two
 * ends of FY2013's interval, and the line's and the rate's nominal and real path. The floor was
 * one under again — 1177 actual against 1176 declared.
 *
 * Recomputed at **1196/82** when the scholarship charts were read and set against the October the
 * rate divides by (#761). Seven bindings, no new carrier, again all on `program/auxiliary-services`:
 * the share's two ends in FY2017 and FY2025, FY2024's floor, and the two growths it compares.
 *
 * Recomputed at **1211/84** when the federal money beside Category 3 was read (#762). Fifteen
 * bindings and two new carriers: `program/emergency-assistance-to-nonpublic-schools`, with EANS's
 * four actuals, its total, its two adjusted appropriations and its size against Category 3, and
 * `revenue-stream/idea-part-b`, which had bound nothing before and now binds the proportionate
 * share's four years, its FY2024 rate, and the agencies and pupils it was owed for.
 *
 * Recomputed at **1222/85** when the scholarship donation credit got a node (#763).
 * `program/scholarship-donation-credit` is the eighty-fifth carrier, binding eleven figures: four
 * years of claims and one year's returns, the tax year 2022 average over the single cap, three
 * estimates from two Tax Expenditure Report editions, and two counts of certified organizations.
 *
 * Recomputed at **1228/85** when LSC's January 2026 *Budget Footnotes* was registered (#780). Six
 * bindings, no new carrier, all on `program/traditional-edchoice-scholarship`: the in-year count
 * and cost for FY2026, the enacted Table 3 estimate for the same year, and the two gaps between
 * them, bound as gaps because the prose argues from the difference. The floor was at its count.
 *
 * Recomputed at **1236/86** when the two special-needs ceilings were dated (#779).
 * `program/autism-scholarship` is the eighty-sixth carrier, binding the FY2025 ceiling, the
 * average award's share of it and what H.B. 96 added. `program/jon-peterson-special-needs` binds
 * five: its FY2025 ceiling, H.B. 96's uniform rise in the maxima and the two ends of the uneven
 * rise it made in the category amounts, and H.B. 33's FY2024 rise. The floor was at its count.
 *
 * Recomputed at **1261/92** when the levy modalities got nodes (#786). Eight bindings on five new
 * carriers: the current expense, permanent improvement, emergency and substitute levies bind one
 * statutory figure each, and the bond levy binds four, R.C. 133.06's two limits and the two
 * per-pupil debt capacity medians. **The floor was seventeen bindings and one carrier under before
 * those were added**, on the reduction-factor branch (#785) this one is stacked on.
 *
 * Recomputed at **1270/93** when capital finance without a vote got a node (#789).
 * `revenue-stream/capital-finance-without-a-vote` is the ninety-third carrier and binds nine: the
 * energy contract's term and the lease-purchase ceiling, the measures R.C. 3313.372 counted
 * before and after H.B. 15, the bidding threshold and its escalator, and three per-pupil debt
 * capacity medians. The floor was at its count.
 *
 * Recomputed at **1274/94** when development exemptions got a node (#788).
 * `revenue-stream/property-tax-exemption-compensation` is the ninety-fourth carrier, binding
 * four: the two exempt-value shares past which H.B. 1 and H.B. 59 relieved a district, the count
 * of exemption authorities R.C. 3317.021(A)(4) carves out of certified exempt value, and the
 * wealth charge's reach, a key the local capacity measure already bound. The floor was at its
 * count.
 *
 * Recomputed at **1301/95** when the TPP replacement schedule was read year by year (#784).
 * `revenue-stream/tpp-replacement-payments` is the ninety-fifth carrier, binding twenty-seven
 * figures: twenty years paid, FY2006 to FY2025, with business and utility summed through FY2015;
 * H.B. 96's two enacted years; the supplement's three paid years and its FY2017 adjusted
 * appropriation; and FY2025's share of the FY2011 peak.
 *
 * Recomputed at **1312/96** when the school district income tax got a node (#787).
 * `revenue-stream/school-district-income-tax` is the ninety-sixth carrier, binding eleven
 * figures from Table SD-2-Q4: the districts with a tax in force in two years and by base, two
 * years of distributions, the rural and small-town count, and the four that test the low-wealth
 * hypothesis. The floor was at its count.
 *
 * Recomputed at **1319/97** when the facilities share rule was read from the statute (#790).
 * `parameter/cfap-required-percentage` is the ninety-seventh carrier, binding seven: the 609
 * districts the FY2025 equity list ranks, New Philadelphia's rank and share on it and its FY2026
 * rank, the percentile the Commission's rank-307 example rounds to, the districts at and lowered
 * by the cap, and H.B. 96's one-time Project Support line. The floor was at its count.
 *
 * Recomputed at **1320/97** when the 2026 Catalog edition closed FY2026 (#781).
 * `program/emergency-assistance-to-nonpublic-schools` binds the FY2026 actual the corpus had said
 * would not exist, and its total and Category 3 share are rebound over five years under keys that
 * no longer name a span. The floor was at its count.
 */
test("the corpus binds no fewer figures than it did", () => {
  expect(bindings.length, "1320 bindings; raise this when you add one").toBeGreaterThanOrEqual(
    1320,
  );
  expect(
    corpus.nodes.filter((node) => node.figures.length > 0).length,
    "97 nodes carry bindings; raise this when a ninety-eighth does",
  ).toBeGreaterThanOrEqual(97);
  expect(
    new Set(bindings.map((binding) => binding.key)).size,
    "every figure the manifest exports is bound by some node",
  ).toBe(manifest.figures.length);
});

/**
 * The figures that matter most are bound in **every** node that states them.
 *
 * This is the finding the whole mechanism comes from. `316`/`290` — the headline distributional
 * claim — is written in three nodes, and the `recognized-valuation` correction reached three of six
 * carriers, leaving two of them publishing the reversed sign under `[verified]`. One carrier bound
 * and two loose would reproduce exactly that: a green gate over a corrected node beside two stale
 * ones.
 */
test("the charge-off comparison is bound in all three nodes that state it", () => {
  const carriers = (key: string) =>
    corpus.nodes.filter((node) => node.figures.some((figure) => figure.key === key)).map((n) => n.id);

  expect(carriers("regime-diff/districts-the-charge-off-pays-more").sort()).toEqual([
    "formula-component/charge-off-local-share",
    "formula-component/fsfp-local-capacity-measure",
  ]);
  expect(carriers("regime-diff/charge-off-zeroes-base-cost-aid").sort()).toEqual([
    "formula-component/charge-off-local-share",
    "parameter/local-share-charge-off-millage",
  ]);
  expect(carriers("regime-diff/median-shortfall-under-the-plan").sort()).toEqual([
    "formula-component/charge-off-local-share",
    "formula-component/fsfp-local-capacity-measure",
  ]);
});

/**
 * The most-repeated computed number in the corpus is bound everywhere it is written.
 *
 * `294 of 609` — how many districts the guarantee pays in the terminal year — is stated in ten
 * nodes across five classes, and until #158's fourth tranche not one of them was bound. That is
 * the #120 shape at its widest: a correction would have had to find ten files, and the corpus has
 * already demonstrated twice that it finds three of six.
 */
test("the guarantee's district count is bound in all ten nodes that state it", () => {
  const carriers = corpus.nodes
    .filter((node) => node.figures.some((f) => f.key === "project/districts-on-the-guarantee"))
    .map((n) => n.id)
    .sort();

  expect(carriers).toEqual([
    "draft-legislation/fund-the-plan-and-retire-the-guarantee",
    "draft-legislation/hb-96-with-refreshed-inputs",
    "formula-component/fsfp-formula-transition-supplement",
    "formula-component/temporary-transitional-aid-guarantee",
    "funding-regime/fair-school-funding-plan",
    "metric/enrolled-adm",
    "parameter/fsfp-phase-in-percentage",
    "parameter/guarantee-funding-base",
    "scenario/fsfp-input-year-refresh",
    "scenario/guarantee-phase-out",
  ]);
});

/**
 * The FY2032 aid band is bound in both nodes that state it, and twice in the one that says it twice.
 *
 * `scenario/guarantee-phase-out` says of its own guarantee count that it "is the one figure on
 * this node that no test pinned" — having already been corrected once, from `294 to 292`, a
 * direction word that contradicted its own numbers and that nothing caught. The six band figures
 * beside it were in exactly the same position, stated in two nodes and three paragraphs with no
 * key between them, until the projected block was exported.
 *
 * # One carrier is still loose, and it is loose on purpose
 *
 * `guarantee-phase-out` states the same six numbers a third time, in its `results` property.
 * Binding them there was tried and `field-unverified` refused it: a figure checked against a
 * crate is offered as a verified claim, and a bare output table states none. No property block in
 * this corpus carries a claim tag, so the alternative was to invent that convention inside a
 * cleanup, which is worse than recording the hole.
 *
 * So a `results` table can still drift from the `findings` paragraph above it. What this test
 * fixes is the shape that actually caused #120 — the same figure in two *nodes*, one corrected
 * and one not.
 */
test("the FY2032 aid band is bound in both nodes that state it", () => {
  const carriers = (key: string) =>
    corpus.nodes
      .filter((node) => node.figures.some((f) => f.key === key))
      .map((node) => node.id)
      .sort();

  expect(carriers("project/fy2032-aid-current-law")).toEqual([
    "metric/enrolled-adm",
    "scenario/guarantee-phase-out",
  ]);
  expect(carriers("project/fy2032-aid-guarantee-removed")).toEqual([
    "scenario/guarantee-phase-out",
  ]);
});

/**
 * The Toledo–Perrysburg pair states each other's figures, and both ends are bound.
 *
 * This is the #120 shape in miniature and the reason #218 finished both nodes in one commit rather
 * than one each. Eight figures are written twice — the per-pupil gap, three function shares for
 * each district, and Perrysburg's disability share, which Toledo's `findings` quotes to make the
 * comparison it corrects. A district page that moved and a comparator that did not is exactly the
 * `recognized-valuation` failure: one carrier corrected, one left publishing the old number under
 * `[verified]`.
 *
 * Named rather than derived. A test that computed "every key both nodes bind" from the corpus would
 * agree with itself after somebody dropped a binding, which is the thing it exists to catch.
 */
test("the district pair binds each shared figure at both ends", () => {
  const carriers = (key: string) =>
    corpus.nodes
      .filter((node) => node.figures.some((figure) => figure.key === key))
      .map((node) => node.id)
      .sort();
  const both = ["education-agency/perrysburg-exempted-village", "education-agency/toledo-city"];

  for (const key of [
    "dispersion/toledo-perrysburg-operating-gap",
    "dispersion/toledo-instruction-share",
    "dispersion/perrysburg-instruction-share",
    "dispersion/toledo-classroom-instruction-share",
    "dispersion/perrysburg-classroom-instruction-share",
    "dispersion/toledo-pupil-support-share",
    "dispersion/perrysburg-pupil-support-share",
    "dispersion/perrysburg-students-with-disabilities-share",
  ]) {
    expect(carriers(key), `${key} is stated in both nodes and bound in one`).toEqual(both);
  }
});

test("the manifest declares the contract this check reads", () => {
  expect(manifest.contract).toBe(READS_CONTRACT);
  expect(manifest.figures.length).toBeGreaterThan(0);
  for (const figure of manifest.figures) {
    expect(figure.owner, `${figure.key} is owned by a crate`).toMatch(/^crates\/[a-z-]+$/);
    expect(Number.isFinite(figure.value), `${figure.key} has a value`).toBe(true);
  }
});

// --- Reading a number out of a sentence -------------------------------------------------------

test("a numeral is read at the precision it is written to", () => {
  // The precision rule, which is the only thing here that needs no per-figure judgement: `$5.1
  // million` claims a figure to the nearest hundred thousand, `$674,561` claims it to the dollar,
  // and each is held to what it claims.
  expect(numerals("$5.1 million withheld", "dollars")).toEqual([
    { value: 5_100_000, precision: 50_000 },
  ]);
  expect(numerals("had $674,561 taken off", "dollars")).toEqual([{ value: 674_561, precision: 0.5 }]);
  expect(numerals("8.20% below total taxable value", "share")).toEqual([
    { value: 0.082, precision: 0.00005 },
  ]);
  expect(numerals("$34.5bn", "dollars")).toEqual([{ value: 34.5e9, precision: 50_000_000 }]);
  expect(numerals("65 of 606 districts", "count")).toEqual([
    { value: 65, precision: 0.5 },
    { value: 606, precision: 0.5 },
  ]);
});

test("a numeral in the wrong unit is not read at all", () => {
  // Rejected rather than coerced. `43 districts, $5.1 million withheld` binds twice — once as a
  // count and once as dollars — and each binding must see only its own number, or the phrase would
  // satisfy a count binding with the dollar figure beside it.
  expect(numerals("43 districts, $5.1 million withheld", "count")).toEqual([
    { value: 43, precision: 0.5 },
  ]);
  expect(numerals("43 districts, $5.1 million withheld", "dollars")).toEqual([
    { value: 43, precision: 0.5 },
    { value: 5_100_000, precision: 50_000 },
  ]);
  // A share is a fraction of one, so a dollar amount in the same sentence is not a candidate for it.
  expect(numerals("$4,448 of it — 46%", "share")).toEqual([{ value: 0.46, precision: 0.005 }]);
  expect(numerals("46%", "dollars")).toEqual([]);
});

test("a scale word is a scale word and not the start of the next one", () => {
  // `m` is millions; `metres` is not. The token boundary is what separates them, and without it
  // "65 more districts" reads as sixty-five million.
  expect(numerals("65 more districts", "count")).toEqual([{ value: 65, precision: 0.5 }]);
  expect(numerals("$793m of charge-off", "dollars")).toEqual([
    { value: 793e6, precision: 500_000 },
  ]);
});

test("a grade band is not a scale suffix, and the token boundary does not catch it", () => {
  /*
   * `\b` stops `more` from being read as millions because `m` is followed by `o`. It does NOT
   * stop `K-8`, because `K` followed by `-` satisfies the boundary — so the scale group takes the
   * `K` and a dollar amount beside a grade band reads a thousand times too large. `K-8` and `K-12`
   * are ordinary words here, so this is the shape that would recur.
   */
  expect(numerals("$20,980,411.17  K-8 intervention specialist units", "dollars")).toEqual([
    { value: 20_980_411.17, precision: 0.005 },
    // The band's own `8`, which is harmless: the caller looks for a numeral equal to the value
    // it bound, not for the phrase to state exactly one.
    { value: 8, precision: 0.5 },
  ]);
  // The band's own digits still read, where the unit admits them.
  expect(numerals("K-8 intervention", "count")).toEqual([{ value: 8, precision: 0.5 }]);
  expect(numerals("$1,200 across K-12", "dollars")).toEqual([
    { value: 1_200, precision: 0.5 },
    { value: 12, precision: 0.5 },
  ]);
  // And a genuine suffix is untouched: only `-` followed by a digit disqualifies it.
  expect(numerals("$8.2m in aid", "dollars")).toEqual([{ value: 8.2e6, precision: 50_000 }]);
});

/**
 * A rank is not readable, in either form the corpus writes one.
 *
 * Recorded as a test rather than only as prose in `.yidam/corpus/README.md`, because it is the
 * reason four of `litigation/derolph-i-1997`'s figures are stated and not bound, and a future
 * reader is otherwise entitled to assume nobody tried.
 *
 * A spelled-out ordinal has no digits at all. A digit ordinal has digits and still yields
 * nothing: the `th` follows `25` with no token boundary between them, so the optional scale
 * group cannot close and the numeral is dropped. That is the same `\b` that stops `65 more
 * districts` from reading as sixty-five million — the rule is right and this is its cost.
 */
test("a rank is not a numeral this check can read, spelled or in digits", () => {
  expect(numerals("seventh highest of fifty-one", "count")).toEqual([]);
  expect(numerals("ranks Ohio 25th of 51", "count")).toEqual([{ value: 51, precision: 0.5 }]);
});

/**
 * A count spelled as a word can bind to the wrong numeral and pass.
 *
 * The hazard that made `parameter/twenty-mill-floor` state its counts in digits. `Twenty
 * districts report an effective Class 1 rate below 20 mills` bound cleanly to a figure of 20 —
 * on the `20` that meant *mills*. One numeral matched, so `phrase-ambiguous` had nothing to
 * report, and the binding was satisfied by a quantity in the wrong dimension.
 *
 * There is no check that catches this: the reader cannot know which of two identical numbers a
 * sentence means. What the corpus does instead is write a computed count in digits, so the
 * numeral that matches is the one the binding is about.
 */
test("a phrase can satisfy a binding with a number that means something else", () => {
  expect(numerals("Twenty districts report a rate below 20 mills", "count")).toEqual([
    { value: 20, precision: 0.5 },
  ]);
  expect(numerals("20 of the 606 report a rate below the floor", "count")).toEqual([
    { value: 20, precision: 0.5 },
    { value: 606, precision: 0.5 },
  ]);
});

test("prose re-wrapped across lines is the same prose", () => {
  // YAML block scalars wrap at whatever column the author left them at, and re-wrapping a
  // paragraph is not a change to what it says.
  expect(flatten("Quartiling the 611\ncomparable districts")).toBe(
    "Quartiling the 611 comparable districts",
  );
});

test("a claim tag is read out of markdown, in every form the corpus writes one", () => {
  expect(claimTags("[verified]")).toEqual([{ tag: "verified", detail: "" }]);
  expect(claimTags("[verified — `crates/regime-diff`]")).toEqual([
    { tag: "verified", detail: " — `crates/regime-diff`" },
  ]);
  // A justification that is itself a markdown link, which is how half the crate citations are
  // written. The inner brackets must not close the tag.
  expect(
    claimTags("[verified — [`crates/dispersion`](../../../crates/dispersion/tests/cupp_fy24.rs)]"),
  ).toHaveLength(1);
  expect(claimTags("Reported as lines [L] and [M]")).toEqual([]);
});

test("the justification beside a tag is read as its detail", () => {
  // The form the corpus writes since the 542-tag pass. `[verified — x]` is not a tag to
  // `yidam lint` and never was; this is what it asks for, and the gate has to still see the
  // citation or the pass empties every binding's attribution at once — which is what `a09ffa8`
  // did and `440e49e` reverted.
  expect(claimTags("[verified] (`crates/regime-diff`)")).toEqual([
    { tag: "verified", detail: "`crates/regime-diff`" },
  ]);

  // Split across two source lines inside one paragraph — 138 of the 542 are written this way,
  // because a citation that is a markdown link does not fit on the line its claim ends on.
  expect(
    claimTags("...districts [verified]\n  ([`crates/dispersion`](../../../crates/dispersion/))"),
  ).toEqual([{ tag: "verified", detail: "[`crates/dispersion`](../../../crates/dispersion/)" }]);

  // One level of nesting, which a markdown link needs and a statute citation needs twice over.
  // Closing on the first `)` would truncate both.
  expect(claimTags("[verified] (R.C. 3317.022(A)(12))")[0]!.detail).toBe("R.C. 3317.022(A)(12)");

  // A blank line ends the reach. A tag that closes a paragraph must not annex a parenthetical
  // that opens the next one.
  expect(claimTags("[verified]\n\n(A separate aside.)")).toEqual([
    { tag: "verified", detail: "" },
  ]);
});

/**
 * Every tag that carries words inside its own brackets: `[verified — x]`, `[verified, x]`,
 * `[verified as proposed]`, `[verified for a; inference for b]`. Bracket-matched, so a markdown
 * link inside the words does not close the tag early, and a span followed by `(` is link text
 * (`[open enrolment clawback](…)`) rather than a tag.
 */
function qualifiedTags(text: string): string[] {
  const found: string[] = [];
  for (const match of text.matchAll(/\[(verified|inference|open|unentered)(?=[^\]])/g)) {
    let depth = 0;
    let end = -1;
    for (let i = match.index; i < text.length; i++) {
      if (text[i] === "[") depth++;
      else if (text[i] === "]" && --depth === 0) {
        end = i + 1;
        break;
      }
    }
    if (end < 0 || text[end] === "(") continue;
    const name = match[1]!;
    const rest = text.slice(match.index + 1 + name.length, end - 1);
    if (/^[\s—–,]/.test(rest)) found.push(text.slice(match.index, end));
  }
  return found;
}

test("the qualified-tag scan finds each spelling #505 found, and nothing else", () => {
  expect(qualifiedTags("x [verified — `crates/project`] y")).toHaveLength(1);
  expect(qualifiedTags("x [verified —\n  crates/foundation] y")).toHaveLength(1);
  expect(qualifiedTags("[verified, as far as those sections go]")).toHaveLength(1);
  expect(qualifiedTags("[verified as proposed]")).toHaveLength(1);
  expect(qualifiedTags("[verified for the ratio; inference for the conclusion]")).toHaveLength(1);
  expect(qualifiedTags("[verified — [the model](../../catalog/m.md) and more]")).toHaveLength(1);

  expect(qualifiedTags("[verified] (`crates/project`) [inference] (the reading)")).toEqual([]);
  expect(qualifiedTags("the [open enrolment clawback](../x.yml) and [verifiedish]")).toEqual([]);
});

test("no corpus node writes a qualified claim tag", () => {
  // `claim-tag-malformed` is a warning and in no baseline, so after the 542-tag pass the folded
  // form came back 45 times across 19 nodes and nothing went red (#505). The spelling is
  // `[verified] (justification)`, and two standings are two tags. A provision not in force is a
  // fact about the node's subject, written in its prose — not a suffix on the evidence tag.
  const found = corpus.nodes.flatMap((node) =>
    qualifiedTags(`${node.summary}\n\n${node.linkText}`).map((tag) => `${node.id}: ${tag}`),
  );
  expect(found, "write `[tag] (justification)`, one standing per tag").toEqual([]);
});

// --- The gate, broken on purpose in each position ---------------------------------------------

/** A node that is correct in every position, and the manifest it is correct against. */
function fixture(): { node: Node; manifest: Manifest } {
  const node: Node = {
    id: "formula-component/example",
    className: "formula-component",
    name: "example",
    label: "Example",
    summary: "65 of 606 districts, and nothing else.",
    description: "65 of 606 districts would receive nothing. [verified — `crates/regime-diff`]",
    linkText: "65 of 606 districts would receive nothing. [verified — `crates/regime-diff`]",
    properties: [],
    findings: null,
    revisions: [],
    unfilled: [],
    figures: [
      {
        key: "regime-diff/zeroed",
        value: 65,
        field: "description",
        as_written: "65 of 606 districts",
      },
    ],
    series: [],
    out: [],
    in: [],
  };
  return {
    node,
    manifest: {
      contract: READS_CONTRACT,
      figures: [
        {
          key: "regime-diff/zeroed",
          owner: "crates/regime-diff",
          unit: "count",
          value: 65,
          label: "Districts the charge-off would zero",
        },
      ],
    },
  };
}

/** Run the check over one node and report only the kinds it found. */
function kinds(node: Node, manifest: Manifest): DiscrepancyKind[] {
  return crossCheck([node], manifest).map((entry: Discrepancy) => entry.kind);
}

test("the fixture the mutations are cut from is itself clean", () => {
  // Without this, a mutation test proves nothing: every one of them would also pass against a
  // fixture that was already failing for an unrelated reason.
  const { node, manifest: mine } = fixture();
  expect(crossCheck([node], mine)).toEqual([]);
});

test("a binding on a key the manifest does not carry is caught", () => {
  const { node, manifest: mine } = fixture();
  node.figures[0]!.key = "regime-diff/renamed";
  expect(kinds(node, mine)).toEqual(["unknown-key", "uncited-figure"]);
});

test("a value the crate does not compute is caught", () => {
  // The leg #131 asks for. The corpus says 65, the crate now says 70, and the node is stale.
  const { node, manifest: mine } = fixture();
  mine.figures[0]!.value = 70;
  expect(kinds(node, mine)).toEqual(["value-disagrees"]);
});

test("a count is compared exactly, so a value off by one is caught", () => {
  const { node, manifest: mine } = fixture();
  node.figures[0]!.value = 66;
  expect(kinds(node, mine)).toEqual(["value-disagrees"]);
});

test("a binding pointed at a field the node does not have is caught", () => {
  const { node, manifest: mine } = fixture();
  node.figures[0]!.field = "findings";
  expect(kinds(node, mine)).toEqual(["field-missing"]);
});

test("a phrase edited out of the prose is caught", () => {
  // The correction that reached the binding and not the paragraph. Reader-facing text still says
  // the old thing; without this leg the gate is green over it.
  const { node, manifest: mine } = fixture();
  node.description = node.description.replace("65 of 606", "70 of 606");
  expect(kinds(node, mine)).toEqual(["phrase-missing"]);
});

test("a phrase that quotes a different number from the one it is bound to is caught", () => {
  const { node, manifest: mine } = fixture();
  node.description += " Against 606 on the other base. [verified]";
  node.figures[0]!.as_written = "Against 606 on the other base";
  expect(kinds(node, mine)).toEqual(["phrase-disagrees"]);
});

test("a phrase where two numbers are the bound value is caught as ambiguous", () => {
  // Not pedantry. A phrase carrying the value twice does not say which occurrence it binds, so an
  // edit to one of them passes on the strength of the other.
  const { node, manifest: mine } = fixture();
  node.description = "65 districts, of which 65 receive nothing. [verified — `crates/regime-diff`]";
  node.figures[0]!.as_written = "65 districts, of which 65 receive nothing";
  expect(kinds(node, mine)).toEqual(["phrase-ambiguous"]);
});

test("a figure bound into a field that claims nothing is caught", () => {
  const { node, manifest: mine } = fixture();
  node.description = "65 of 606 districts would receive nothing.";
  node.linkText = node.description;
  // Both, and in this order: the tag carried the crate citation as well as the confidence.
  expect(kinds(node, mine)).toEqual(["unattributed", "field-unverified"]);
});

test("a summary is exempt from the claim tag and only a summary is", () => {
  const { node, manifest: mine } = fixture();
  node.figures[0]!.field = "summary";
  node.figures[0]!.as_written = "65 of 606 districts";
  expect(kinds(node, mine)).toEqual([]);
});

test("a node that binds a crate's figure and never cites that crate is caught", () => {
  const { node, manifest: mine } = fixture();
  const loose = "65 of 606 districts would receive nothing. [verified — the department's sheet]";
  node.description = loose;
  node.linkText = loose;
  expect(kinds(node, mine)).toEqual(["unattributed"]);
});

test("a figure no node binds is caught, so the manifest cannot grow past the corpus", () => {
  const { node, manifest: mine } = fixture();
  mine.figures.push({
    key: "regime-diff/nobody-quotes-this",
    owner: "crates/regime-diff",
    unit: "count",
    value: 1,
    label: "A figure exported and never cited",
  });
  expect(kinds(node, mine)).toEqual(["uncited-figure"]);
});

test("the same phrase in two nodes is two bindings, and one going stale fails alone", () => {
  /*
   * The blast-radius property, stated as a test rather than as a hope.
   *
   * Two nodes state the same figure. The crate moves. Correcting one of them must leave the gate
   * red — that is the whole difference between this mechanism and the `[verified — crates/X]`
   * string it replaces, which went green after three of six carriers were fixed.
   */
  const { node, manifest: mine } = fixture();
  const second: Node = { ...node, id: "parameter/example-two", figures: [{ ...node.figures[0]! }] };

  mine.figures[0]!.value = 70;
  expect(crossCheck([node, second], mine).map((entry) => entry.node)).toEqual([
    "formula-component/example",
    "parameter/example-two",
  ]);

  // One carrier corrected, in both its value and its prose. The other still fails.
  node.figures[0]!.value = 70;
  node.description = node.description.replace("65 of 606", "70 of 606");
  node.figures[0]!.as_written = "70 of 606 districts";
  expect(crossCheck([node, second], mine).map((entry) => entry.node)).toEqual([
    "parameter/example-two",
  ]);
});
