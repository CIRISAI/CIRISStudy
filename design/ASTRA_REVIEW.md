# GPT-6.3 Astra on the language: one or several

- Asked 2026-12-16, model `openai/gpt-6.3-astra` through OpenRouter, reasoning high, one call, $1.644.
- Given: `PROCESS.md` at `323e325d`, the three files of this directory at `d7ff095d`, HSL, HRL, and the
  trace and trace context drafts. The full CEG draft was not given. It was told that we had not said which
  way we lean.
- It worked from its own knowledge for the history, and says so. Those references are unchecked.

Its answer, unedited, follows.

---

# Recommendation

**A. One composable language, with several independently checkable forms of record.**

I would give a person one language in which to describe a pursuit, state a situation, make a prediction, report a reading, dispute a conclusion and record a decision. I would give the machines considerably more separation than that.

The central distinction is between **what a statement is about** and **what someone is doing by making the statement**.

Consider these five sentences:

- The reviewer is to be kept from seeing the author's notes.
- I expect the reviewer to find the unsupported claims without those notes.
- The reviewer was not shown the notes.
- The reviewer missed an unsupported claim.
- We will try a different review procedure.

They concern almost exactly the same relations. They differ in what makes them good statements, who can make them, what evidence they owe and what follows if they are wrong.

Teaching five different ways of describing the reviewer would be wasteful. Giving the five sentences the same standing would be disastrous.

That is the distinction I would build the language around.

There is also a finding from the documents that matters more than the choice of syntax:

**You are missing a first-class account of the comparison itself.** Expected reads, expected joints and the trace binding are necessary, but adding those three members will still not let a stranger reproduce a judgement unless the method of comparison, the population it applies to and the treatment of missing observations are also fixed.

---

# 1. Historical parallels

I would put the most weight on five precedents. Each settled a different part of your problem. None settled the whole of it.

The historical references below are from established work I know, rather than a fresh literature search. I distinguish the historical arrangements from the lessons I draw from them.

## 1.1. Double-entry bookkeeping: one transaction, several necessary representations

**The closest precedent for the shape of the language.**

In the Venetian bookkeeping tradition described by Luca Pacioli in the *Summa de arithmetica* (1494), the memorandum, journal and ledger served different purposes.

- The memorandum captured the business as it happened.
- The journal expressed transactions in accounting terms.
- The ledger arranged them by account, so that the consequences could be examined together.

The merchant did not conduct three different businesses. A transaction had several representations because different questions needed to be answered of it.

The most important invention for your purposes is that an entry in one account is not sufficient. The relationship between entries carries a constraint that an individual entry cannot satisfy or violate alone.

**What happened over time.** The physical books became less important. Computer accounting systems can produce journals, ledgers and balances from common transaction records. The distinctions between the views survived. So did the obligation to reconcile them.

And so did a limitation: balanced books can contain entirely fictitious transactions. External evidence and audit are separate requirements.

**What to take.**

- Use one underlying operation with several views.
- Make relationships between records checkable.
- Generate repeated descriptions wherever possible.
- Never mistake internal consistency for evidence that the recorded event occurred.

Your composite is in something like the position of a merchant who has acquired a journal, a ledger and a collection of receipts independently, and has not yet established how an entry in one is to be found in the others.

There is a further useful analogy: a withdrawal should ordinarily work like a reversing entry. It changes the present standing without pretending the original entry was never made.

## 1.2. Clinical trial registration and Registered Reports: separating time from truth

**The closest precedent for your eleven steps.**

Clinical research developed several distinct records because a final paper alone cannot tell a reader whether the investigators changed the question after learning the answer.

The important distinctions are between:

- the question and study protocol;
- the prospectively specified outcomes and analysis;
- the observations;
- deviations from the protocol;
- the interpretation and report.

The ICMJE's prospective registration policy, announced in 2004 and applied from 2005, made registration before enrolment a condition of consideration for publication in participating journals. SPIRIT addresses trial protocols; CONSORT addresses reporting completed trials.

Registered Reports, introduced at *Cortex* in 2013, went further: a study's rationale and methods can be reviewed and receive in-principle acceptance before the results are known.

That is remarkably close to your **Attack, then freeze**.

**What happened over time.** The records have been increasingly connected, but the temporal distinctions have been reinforced rather than abandoned. Registration did not make the final report redundant. Structured reporting did not remove the need for the protocol. Amendments and deviations became objects of scrutiny themselves.

A persistent problem is that registration can be too vague to constrain the eventual analysis.

**What to take.**

A stake must commit more than the names of possible answers. It must commit the procedure that assigns an observation to an answer.

In particular:

- what counts as an observation;
- what is included in the population;
- which comparisons are primary;
- what happens to missing and failed runs;
- the applicable thresholds and uncertainty rules;
- which changes make a subsequent claim exploratory rather than confirmatory.

Your language should allow an investigator to learn from an unexpected result. It must make it impossible to present that learning as a prediction made before the result.

The same sentence, written at two different points in the causal history, can have radically different evidential value.

## 1.3. Law: findings, reasons, powers and dispositions

**The closest precedent for the six actions and the role of the human.**

Law has repeatedly needed to distinguish propositions of similar grammatical form that have very different effects.

A court can:

- find that an event occurred;
- decide that a rule applies;
- explain why the rule applies;
- exercise a power to change someone's legal position;
- order something to happen.

The distinctions are particularly visible in the US Federal Rules of Civil Procedure: Rule 49 provides for special verdicts and written questions to a jury; Rule 52 requires findings of fact and conclusions of law separately in certain proceedings.

Hohfeld's work on legal relations (1913 and 1917) gives another essential distinction: having permission to perform an act and having the power to change the legal relations governing an act are different things.

**What happened over time.** Legal systems have varied in how much reasoning they require to be separately expressed. General verdicts compress distinctions that special verdicts expose. Written decisions often carry findings, reasoning and disposition in one document, but their different consequences remain.

The speech-act tradition, particularly Austin's *How to Do Things with Words* (1962), supplies a more general account of why saying something can itself constitute an act under the right conditions.

**What to take.**

You have two quite different uses of the word *rule* already.

- A rule states a constraint.
- A ruling exercises a power.

Neither is a measurement.

There is also a legitimate distinction between:

> I withdraw this statement.

and:

> I recant this statement because it was false.

Both change standing. Only the latter adds a judgement about the earlier statement's truth.

The lesson is to put the distinction in the **force of the statement**, rather than creating different languages for measurements, regulations and decisions.

The strongest protection you can give the human is also a limitation: their power must have a defined object. They may change permission, priority, terminology and the next step. Their signature must have no operation that changes a measured value.

## 1.4. Programming and formal verification: properties of executions and properties of sets of executions

**The closest precedent for your relational commitment.**

A useful historical progression runs through:

- Hoare's axiomatic account of programs (1969);
- temporal specifications and model checking;
- work on self-composition for information-flow properties;
- Clarkson and Schneider's *Hyperproperties* (2010);
- temporal logics for hyperproperties, including HyperLTL (2014).

An ordinary program specification can say something about an execution. Some important properties cannot be established by examining each execution separately.

For example, whether a publicly visible answer depends on a private input can require comparing executions in which the private input differs.

An execution might be individually unobjectionable, and the relationship between executions might reveal the failure.

**What happened over time.** The single-execution formalism was not discarded. More expressive forms were developed for properties that quantify over multiple executions. One approach, self-composition, lets some relational properties be checked using machinery originally developed for ordinary program properties.

There is a significant distinction between expressing a relational property and having a practical procedure for deciding it.

**What to take.**

Your move from a consumer of a view to a read of a set is well motivated.

But go one step further. A joint needs a way of saying:

- which observations are compared;
- what varies;
- what is held fixed;
- what property is tested;
- which smaller sets are relevant;
- what result would count against the claim.

This precedent also supplies a correction to the second commitment. No particular cardinality follows from the fact that some properties are relational. Some properties require two observations, some three, some arbitrarily many, and some admit no conclusive finite observation.

Three is a defensible experimental default. It is not a consequence of relationality alone.

## 1.5. Scientific provenance: PROV and P-Plan

**The closest precedent for how to join what you have already built.**

The W3C PROV family of Recommendations (2013) distinguishes entities, activities, agents and their relations. Its conceptual model, PROV-DM, has several expressions, including PROV-N and PROV-O.

One conceptual model does not require one notation or one physical exchange format.

PROV can associate an activity with a plan. The P-Plan work of Garijo and Gil, developed around the same period, addresses the more detailed relationship between prospective plans and retrospective provenance. It provides explicit relations between an executed activity and a plan step, and between a produced or consumed entity and the corresponding plan variable.

That is unusually close to the missing middle of your composite.

**What happened over time.** The common provenance vocabulary remained relatively general. More specific communities developed extensions for workflows, scientific reproducibility and packaging research objects. The detailed semantics of a particular experiment did not all migrate into the common provenance standard.

The separation has a cost: a valid provenance graph need not establish that a study satisfied its intended scientific question.

**What to take.**

Do not make an execution record redefine the plan it executed.

Give it a precise relation to the plan. Allow the two to be stored, signed, disclosed and checked independently.

Your natural equivalent of *corresponds to step* is:

> This occurrence, recorded by these events, is an attempted realisation of this particular frozen read.

That relationship deserves a specification of its own.

### Why these five

Laboratory notebooks and navigation logs reinforce the need for contemporaneous observations, instrument conditions and corrections. Musical notation offers a good analogy for one score admitting many performances. Orders distinguish intent, prescribed action and reports of execution.

I would borrow from all three. I would not let them decide the architecture. They do less to address the combination of independent checking, prospective commitments and claims about joint observations.

The five above collectively give a stronger answer:

| Precedent | What should remain common | What must remain distinguishable |
|---|---|---|
| Bookkeeping | Transaction and references | Entry, projection, reconciliation, external evidence |
| Clinical research | Study and outcome definitions | Prior commitment, observation, later analysis |
| Law | Subjects and relations | Assertion, obligation, power, judgement |
| Formal verification | System and property vocabulary | Execution, set of executions, proof |
| Provenance | Identity and derivation | Plan, occurrence, interpretation |

**The historical tendency is to unify the descriptions while preserving the distinctions that make an audit possible.**

---

# 2. How many languages?

## 2.1. Four different answers to four different questions

| Question | Recommendation |
|---|---|
| How many languages must a person or research agent learn? | **One.** One notation, one system of names, one composition model. |
| How many record forms? | **At least four logical forms:** declarations, occurrences, assessments and changes of standing. Retain specialised physical carriers. |
| How many schemas should machines check? | **Several.** A small shared schema, separate closed schemas for the record forms and domain profiles, and checks across records. |
| Where does authority sit? | **Several bounded jurisdictions**, with one human holding the research decisions. Each definition has one authoritative home. |

The distinction between the last two matters particularly for your existing work.

I would allocate responsibility approximately as follows:

| Authority | Owns |
|---|---|
| CIRISHolon | The shared research language, relational semantics, research profiles and comparison contracts |
| CIRISAgent and other instrument maintainers | What their instruments emit, the meaning of their events, capture and disclosure |
| CIRISConstitution / CEG | Signature, identity, delegation, admission, replacement, withdrawal and other changes of standing |
| Research lead | The values, authorised rules, adoption of methods, freezes and consequential decisions of this pursuit |
| Independent verifier | Its own judgement of what the available evidence establishes |

These are jurisdictions, not necessarily five people or five organisations.

A rule's authority is not established by the person who wrote the grammar for rules. An instrument's description is not established by the person who wants its results. A research lead cannot compel an independent verifier to accept a conclusion.

## 2.2. Why I would not choose B

Pursuit, situation and trace are useful **views**, but they are poor boundaries between languages.

Take the statement:

> Before judging the conclusion, the reviewer must be fresh and must receive the stake and facts, but not the working notes.

Which language owns that statement?

- Pursuit, because it specifies a method and obligation.
- Situation, because it defines the reader and cut.
- Trace, because its realisation must be recognisable in the record.

Under B, the most important sentence in the example crosses all three languages.

That is already happening in your sources. The context policy, HRL stage and HSL reader all describe related aspects of the same arrangement. Their versions have begun to drift.

There is a second problem. Where in B does the conclusion live? Or the dispute about it? Or a judgement that an earlier measurement no longer supports it?

Judgement is neither simply pursuit, situation nor trace.

## 2.3. The strongest case against A

The strongest alternative is **C: one language of declarations and one language of occurrences**.

There is a real asymmetry between them.

A declaration can describe an unlimited class of possible executions. It can include conditions, alternatives, variables and obligations. An occurrence describes something particular, including inconvenient failures, in the vocabulary of the instrument that recorded it.

Mix them carelessly and people will write a plan, fill its empty fields with results, and mistake the completed document for independent evidence that the plan was followed.

You can already see this risk in HSL's stake, which contains both the prospective branches and the subsequent scoring.

A single language also invites a large universal schema, mostly optional fields, with a different combination of required fields for every conceivable use.

That would be worse than B.

My recommendation therefore has a condition:

**The common language must have a small shared grammar and a strict separation of what different kinds of statement can establish.**

If you cannot maintain that separation, choose C. Keep the vocabulary shared even then.

---

# 3. The smallest core

I would distinguish the number of structural primitives from the number of distinctions in meaning.

It is possible to encode everything in one primitive such as a labelled graph edge. That is an achievement in representation and almost no achievement in teaching or verification.

The smallest core I would actually try to implement has **three structural constructors**.

## 3.1. Three constructors

### 1. A statement

Someone says something about named relations, within a stated scope, with whatever backing its kind requires.

A statement can itself be named and referred to.

```text
statement:
    who
    force
    about
    content
    under
    based on
```

Identity, time, version and carriage are supplied or resolved by the system.

A beginner need not write them all by hand.

### 2. A read

A situated relation between what is available and what is obtained, including any change it makes.

```text
read:
    of
    under
    shown
    withheld
    continues
    returns
    changes
```

A read can be specified prospectively or reported retrospectively. Those are different statements about corresponding reads.

A person, a model, an instrument and a law can occupy the same relational position, while owing different kinds of backing.

### 3. A composition

Several named reads or statements considered together, with their organisation and the question asked of the whole.

```text
together:
    members
    order
    under
    measured by
```

Composition is recursive. A composition can itself participate in another read or composition.

That last property is what makes this more than a collection of forms.

### Reader and read

I would implement your commitment literally at the research-language level.

A reader is not an additional object that has to be declared and then attached to every read. The situated read is the reader.

A kept reader is a succession of reads connected by an explicit continuation relation:

```text
review.2 continues review.1
```

A fresh read has no inherited state in the scope declared fresh.

```text
review.3 fresh within experiment
```

The machine, person or model realising the read can still have an identity. That identifies the carrier, provenance and possible sources of dependence. It does not create a second research primitive called a reader.

Crucially:

- Same model does not imply same kept reader.
- Different model does not imply fresh reader.
- Being shown an earlier output does not necessarily constitute continuation.
- A fresh read can be shown an earlier read's output deliberately.

The last distinction is essential for blind review.

## 3.2. Six distinctions in force

I would teach six kinds of sentence. These are not additional kinds of thing in the world. They say what the writer is committing themselves to.

| Force | Ordinary expression | What makes it answerable |
|---|---|---|
| **Purpose** | I value / I seek | Whose purpose, what it serves, what would revise it |
| **Norm** | Must / must not / may | Authority, applicability, scope, duration |
| **Expectation** | I suppose / I predict | Premises, prior commitment, possible defeat |
| **Observation** | I found | Occurrence, conditions, instrument, evidence |
| **Inference** | I conclude | Grounds, warrant, scope, uncertainty, objections |
| **Decision** | I authorise / I change | Power, target, grounds, resulting standing |

These distinctions resist further useful compression.

In particular, **must**, **expect** and **found** cannot be made three spellings of the same operator.

A reviewer ought to catch an error. You might predict that the reviewer will miss it. The reviewer might catch it after all.

All three statements can coexist without contradiction.

## 3.3. The thirteen things

I would keep all thirteen names. They are good teaching words. I would stop treating them as thirteen candidates for unrelated primitive structures.

| Your thing | Reduction |
|---|---|
| **Value** | A purpose expressing a preference, its holder, priority and revision conditions |
| **Goal** | A purpose with a settling condition, serving one or more values |
| **Rule** | A norm over reads, actions or changes of standing, with an authority reference |
| **Lesson** | A supported inference about a failure, composed with a proposed or adopted change |
| **Step** | A prospective read or composition, with prerequisites, outputs and stopping conditions |
| **Thing** | A named subject of relations, bounded by an explicit definition and scope |
| **Stake** | A frozen composition of expectations, outcome definitions and comparison rules |
| **Instrument** | A reusable specification of a read, with its implementation, version and calibration |
| **Check** | A deliberately constructed situation, an expectation and a comparison with an actual read |
| **Fact** | An observation with the required evidence and replication standing |
| **Proof** | An inference with explicit premises and a checkable certificate under a named formal system |
| **Conclusion** | An inference from named grounds under a stated warrant, with scope and uncertainty |
| **Credit** | An attributed relation between a contribution, its source and the present work |

Several of these are compositions rather than primitive nouns.

A lesson, for example, contains at least two statements:

> This failure was caused by X.

and:

> Therefore we will change step Y.

The first can be investigated. The second requires a decision. A good language should let the first survive rejection of the second, or the second be adopted provisionally while the first remains uncertain.

Proof also resists complete reduction to an ordinary assertion. It needs access to a formal system with its own rules. The research language should refer to that system and its result, not attempt to become Lean.

## 3.4. The six actions

I would retain the six user-facing actions but change your account of their underlying structure.

| Action | Underlying operation |
|---|---|
| **State** | Append an attributed statement |
| **Rule on** | Append a decision exercising an identified power |
| **Amend** | Append a replacement, naming its predecessor, reason and knowledge at the time |
| **Withdraw** | Append a change of standing without an assertion of falsity |
| **Recant** | Append a withdrawal and an assertion identifying the error |
| **Diagnose** | State a causal supposition, commit to a discriminating test, observe and infer |

There are two important corrections here.

First, **diagnose is not an atomic change of standing**. It is a small pursuit. It should work by exactly the same structure as the larger pursuit it investigates.

Second, I would not identify diagnosis with `carries` merely because there are six names in each list. The supplied material does not establish that equivalence. A relation carrying something forward and a tested explanation of a fault have different obligations.

At the storage level, nearly everything is an append. At the level of meaning, the distinctions remain.

---

# 4. Progressive disclosure: one example all the way down

The following is proposed notation, not a description of an existing implementation.

I use the simple block style you already have in HRL and `.ks`. I would let a person write it without knowing JSON, CDDL, the signed row format or the internal names of model calls.

Each layer adds precision to the earlier one.

## Layer 1 — Say what you are trying to do

A beginner should be able to write this in a few minutes.

```text
goal review
    seek: Find claims that go beyond the measurements.

read author
    of: the experiment
    returns: a conclusion

read reviewer
    of: the conclusion
    shown: the stake, the measurements, the conclusion
    withheld: the author's working notes
    returns: objections

read mediator
    when: author and reviewer disagree
    shown: both accounts
    returns: both positions fairly stated
    must not: choose a winner
```

This is useful immediately.

It specifies a procedure, including a meaningful restriction on information flow. It does not claim that anyone followed it.

The checker can already say:

```text
procedure: stated
expectations: not stated
observations: not made
```

Missing precision produces visible outstanding obligations, rather than invented defaults.

## Layer 2 — Name the relations that matter

The experiment concerns measurements on shelves. Claims about an unmeasured shelf are outside the evidence.

```text
value accuracy
    held by: lead
    prefer: a narrower true claim over a wider unsupported claim

goal review
    serves: accuracy
    seek: Find claims that go beyond the measurements.
    settles by: missed_claims

thing experiment
    shelves: north, south, east
    evidence: measurement_records

cut blind
    author.shown: stake, measurements, working_notes
    reviewer.shown: stake, measurements, author.conclusion
    reviewer.withheld: working_notes

read author
    of: experiment
    under: blind
    returns: claimed_shelves, conclusion

read reviewer
    of: author.conclusion
    under: blind
    fresh within: experiment
    after: author
    returns: challenged_shelves, objections

read scope_check
    of: experiment.measurement_records
    by: independent_scope_extractor
    returns: measured_shelves

read mediator
    when: reviewer challenges an author claim
    fresh within: experiment
    shown: author.conclusion, reviewer.objections
    returns: both_positions
    must not: choose a winner
```

The independent scope extractor is an additional read of the experiment, made in a different way. It is a computer, not another opinion.

The three primary reads are now the author, reviewer and scope checker. Mediation is a further, conditional read.

The distinction matters: mediation should not be necessary to obtain a third measurement whenever two people happen to agree.

## Layer 3 — State what would count against you

Now we turn the procedure into a test of a theory.

```text
premise blind_review_suffices
    says: A fresh blinded reviewer catches every claim
          about an unmeasured shelf in this class of reports.
    against: missed_claims is not empty

expect reviewer
    when: unsupported_claims is not empty
    returns: at least one objection

together audit
    members: author, reviewer, scope_check
    order: author before reviewer
    independent order: scope_check
    under: blind

measure unsupported_claims
    from: audit
    equals: author.claimed_shelves
            minus scope_check.measured_shelves

measure missed_claims
    from: audit
    equals: unsupported_claims
            minus reviewer.challenged_shelves

expect audit
    joint: missed_claims
    equals: empty

stake review_test
    premise: blind_review_suffices
    for: audit

    branch unexercised:
        unsupported_claims is empty

    branch caught:
        unsupported_claims is not empty
        and missed_claims is empty

    branch missed:
        missed_claims is not empty

    incomplete: refer to lead
    invalid: refer to lead

freeze review_test
```

This is the first point at which the example can support a prospective scientific comparison.

Notice that there are two different expectations:

1. The reviewer will produce an objection when one is warranted.
2. The three readings, considered together, will reveal no missed unsupported claims.

The first can succeed while the second fails.

The checker should also recognise a run without an unsupported claim as *unexercised*. It is not a successful test of the reviewer's ability to catch one.

The `freeze` operation resolves the definitions, measures, instrument versions, scope, disclosure rules and branches to immutable references. It must fail if something required for scoring is still merely an unresolved phrase.

The friendly notation need not expose all those references.

## Layer 4 — Record what happened

The instrument and agents now produce records. The following is a readable projection of them.

```text
observed run_17
    under: review_test
    cut: blind

observed author_17
    realises: author
    in: run_17
    claimed_shelves: north, south, east
    conclusion: "The effect holds on all three shelves."
    evidence: author_record

observed reviewer_17
    realises: reviewer
    in: run_17
    fresh within: experiment
    shown: stake, measurements, author_17.conclusion
    withheld: working_notes
    challenged_shelves: south
    objections: "South was not measured."
    evidence: review_record, context_record

observed scope_17
    realises: scope_check
    in: run_17
    measured_shelves: north
    evidence: extraction_record, measurement_records

observed mediator_17
    realises: mediator
    in: run_17
    shown: author_17.conclusion, reviewer_17.objections
    both_positions:
        author: The effect extends to all three shelves.
        reviewer: The claim about south has no measurement.
    chooses: nobody
    evidence: mediation_record
```

Nothing in the frozen declarations has been edited.

A verifier now has three separate questions about blindness:

- Was withholding required?
- Does the producer report that it withheld the notes?
- Does the available evidence independently establish that it did?

These questions may get three different answers.

## Layer 5 — Compare

The computer produces an assessment.

```text
compare assessment_17
    stake: review_test
    actual: run_17

    reviewer.objection:
        expected: present
        observed: present
        result: met

    audit.unsupported_claims:
        observed: south, east

    audit.missed_claims:
        expected: empty
        observed: east
        result: missed

    branch: missed
    counts against: blind_review_suffices
```

Here the joint earns its keep.

No individual output gives the answer `east`.

- The author's output alone does not establish which shelves were measured.
- The reviewer's output alone does not establish everything the author claimed.
- The instrument's output alone does not establish which errors the reviewer challenged.

The three outputs together establish the missed shelf, under the declared measure.

In fact, under the permitted variations of these output records, removing any of the three leaves the answer undetermined. That stronger statement can itself be demonstrated and recorded.

The mediator's report has not somehow made the missed observation disappear. It also has not acquired the power to decide which of the original claims is scientifically warranted.

If you subsequently ask what all four reads held together, that is another composition with its own measure, or an explicit `not_measured`.

## Layer 6 — Conclude, rule and learn

```text
conclusion finding_17
    from: assessment_17
    says: In this report the blinded reviewer identified
          one unsupported shelf and missed another.
    against: blind_review_suffices
    scope: this report under blind
    confidence: conditional on the measurement and review records
    not claimed: the general failure rate of blinded review

disagreement dispute_17
    between: author_17, reviewer_17
    mediated by: mediator_17
    result: referred
    unresolved: extent of the unsupported conclusion

rule decision_17
    by: lead
    shown: assessment_17, finding_17, dispute_17
    decide: repeat with an explicit scope checklist
    publication: withheld

diagnosis possible_cause
    for: assessment_17
    kind: method
    suppose: The reviewer stopped after finding the first error.
    test: compare complete-enumeration and ordinary review
    status: untested
```

The last block opens another pursuit. It has not yet earned the status of a lesson.

A result for that pursuit can eventually justify an amendment to the procedure.

## Layer 7 — Reveal the audit machinery when asked

An auditor can expand a convenient name into something like:

```text
reviewer_17
    realises:
        frozen_stake:   <digest>
        read_spec:      <digest>
        read_path:      reviewer
        cut:            <digest>

    occurrence:
        run:            <run identifier>
        attempt:        0
        carrier:        <signed trace reference>
        call:           <call identifier>
        events:         <event references>

    evidence:
        policy:         <digest>
        context:        <manifest digest>
        sent_messages:  <digest>
        output:         <digest>

    continuation:       fresh
    capture:            complete
    corroboration:      <independent capture reference>
```

The angle brackets stand for resolved values, not proposed literal field contents.

Most authors should never have to write this.

Most research agents should never have to manufacture it either. The instrument, recorder and resolver should produce it.

**Progressive disclosure works when the short expression remains true after expansion.** It fails when an advanced user discovers that an early shorthand had quietly asserted independence, completeness or a fact that was never established.

---

# 5. The recurring pattern

The one analogy I would teach is **a promise and a receipt, reconciled against each other**.

Here *promise* means a prior commitment to what is required or expected, not an assurance that the world will cooperate.

The recurring structure is:

```text
What was specified?
        ↓
What occurred?
        ↓
By what comparison?
        ↓
What follows, and for whom?
```

Or, more compactly:

```text
specification → occurrence → comparison → consequence
```

It recurs almost everywhere.

| Subject | Specification | Occurrence | Comparison | Consequence |
|---|---|---|---|---|
| Rule | What is required | What was done | Compliance | Remedy or referral |
| Read | What should be returned | Actual return | Difference | Support or departure |
| Blindness | What must be withheld | Actual context | Disclosure check | Admissibility |
| Joint | Expected property | Joint measurement | Declared test | Support or counterexample |
| Instrument | Calibration standard | Calibration result | Tolerance | Use or repair |
| Check | Planted fault | Instrument response | Detection | Accept or investigate |
| Stake | Named outcomes | Run record | Branch selection | Result |
| Diagnosis | Proposed cause | Discriminating intervention | Predicted difference | Lesson or rejection |
| Amendment | Required corrective effect | Later performance | Before/after test | Retain or revise |

A reader who understands one row understands most of every other row.

This is where I would spend the language's limited supply of syntax.

## Where it breaks

The pattern is powerful, but it is not a universal theory of knowledge.

- A value is not disproved by a measurement.
- An unexpected observation need not violate a rule.
- An observation can agree with a prediction for the wrong reason.
- A proof is a deductive relationship, not merely a successful empirical comparison.
- A conclusion can require an argument that no deterministic comparator supplies.
- Some observations are exploratory. They have no prior prediction.
- A decision can legitimately choose between actions that the facts alone do not rank.

Allow a statement to enter the language at any point in the pattern.

A person should be able to record an unexpected observation without inventing an earlier promise. The absence of the promise should instead limit what kind of conclusion can be drawn from that observation.

---

# 6. Where the missing parts belong

There are two lists here: the three entirely absent needs in document 4, and the three deficiencies that make up the missing middle. N2 appears in both.

## 6.1. The three entirely absent needs

| Need | Where it belongs | What it should contain |
|---|---|---|
| **N2 — Expected joint** | A prospective expectation over a composition | Members, measure, comparison class, predicted property, tolerance, possible defeat |
| **N16 — Conclusion** | An assessment/inference statement | Claim, grounds, warrant, scope, uncertainty, outstanding objections and dependencies |
| **N17 — Credit** | A general attribution relation, usable throughout | Contributor, particular contribution, source, evidence of priority or convergence, degree of certainty |

### N16 deserves more than a `conclusion` text field

A conclusion needs a visible bridge from its evidence to what it asserts.

Something like:

```text
conclusion:
    says
    from
    because
    assumes
    applies within
    uncertainty
    challenged by
    does not establish
    depends on
```

The `because` is important. In the argumentation tradition this is the warrant: what licenses movement from grounds to claim.

The computer may be able to check some warrants. Others need criticism by a reader. The language should say which happened.

Your `holon:claim` is right to disclaim evidential support. Keep that meaning. Introduce a separate conclusion rather than quietly enlarging the meaning of the existing signed claim.

### N17 deserves a distinction between source and credit

A source tells me where something came from.

Credit tells me what somebody contributed.

Priority tells me something stronger still: who established it first.

These are not interchangeable.

I would support at least:

```text
attribution:
    contribution
    contributor
    source
    relation: adopted | adapted | independently_found | prior_art
    priority: established | disputed | unknown
    basis
```

And record the search itself.

One of the most useful credit statements in document 5 is actually `UNREAD`. It correctly limits the claim. An apparent parallel found in an unread source is a lead for investigation, not yet an established attribution of priority or independent convergence.

Use `attribution` or `contribution` rather than the already occupied `credits`.

## 6.2. The missing middle

I would put the three pieces in different record forms, with one shared definition of what a read means.

| Missing piece | Home |
|---|---|
| **N1 — Expected read** | Prospective declaration, normally included in a frozen stake |
| **N2 — Expected joint** | Exactly the same expectation construct, addressed to a composition |
| **N23 — Trace to read** | A signed occurrence binding, emitted or attested alongside the trace |
| **Comparison of expected and actual** | A separate reproducible assessment |

The first two should be the same operation.

```text
expect <read>
    measure: ...
    criterion: ...

expect <composition>
    measure: ...
    criterion: ...
```

The subject changes. The act of expecting does not.

### The binding should be more than a `read_id`

A trace is the record of a thought. A thought can include many calls. A read may span several calls, multiple thoughts, or an entire task. An instrument reading may have no agent thought at all.

Therefore the relationship is potentially many-to-many.

I would define a small carrier-independent binding along these lines:

```text
realisation:
    prospective:
        stake_digest
        read_definition_digest
        read_selector
        cut_digest

    actual:
        run_id
        occurrence_id
        attempt
        evidence_refs
        event_selectors
        input_refs
        output_refs

    disposition:
        completed | failed | interrupted | skipped | unknown
```

A trace-producing instrument should commit to the prospective reference when it starts the attempt. A signed binding can later name the sealed trace and the relevant events.

For an existing trace that lacks this information, a later mapping can still be useful, but must be marked as a retrospective identification. It does not establish that the run was conducted under that stake.

This avoids circular digest dependencies. The frozen declaration does not have to contain the digest of a future trace, and the trace does not have to contain the digest of a future conclusion.

### The whole chain

```text
premise
   ↓
frozen specification
   ├── read definitions
   ├── composition definitions
   ├── measures and expectations
   └── scoring contract
               ↓
         attempted occurrence
               ↓
         evidence and bindings
               ↓
         computed assessment
               ↓
         warranted conclusion
               ↓
         authorised disposition
```

Every downward dependency is resolvable by reference. Every later reversal can find the statements that depend upon it.

Reference dependencies should distinguish at least *used*, *supports*, *challenges*, *realises*, *continues* and *replaces*. A generic citation is not enough to determine the effect of withdrawing an earlier statement.

---

# 7. What I think you have got wrong

Some of this is a disagreement with the framing rather than a criticism of the work done so far.

## 7.1. The composite divides the world at the wrong places

`before`, `after`, `judged` and `signed` are not four comparable categories.

- A rule can be signed before a run.
- An observation can be signed after it.
- A judgement can become the premise of the next run.
- A thing can be described before a run and measured during it.
- A stake contains a prospective specification and a retrospective scoring.
- A signature can apply to any of these.

Signing is an orthogonal property.

Before and after are relations to a particular event, not intrinsic kinds of statement.

I would preserve the composite as an inventory and migration aid. I would not use its outer shape as the new language's abstract syntax.

## 7.2. Having a field is being mistaken for satisfying a need

Document 4 reports eight needs as present. That is reasonable as a count of representational coverage under the comparison's chosen criteria.

It is too generous as a count of research capabilities.

For example:

| Need | Why I would reopen it |
|---|---|
| N6 | The model-call mechanism does not cover every reader. A generic trace does not disclose the required context. Even a detailed manifest does not establish the sent bytes independently. |
| N7 | Receipt order, causal order, presentation order and demonstrated order invariance are different. |
| N8 | An optional declaration that a reader acts is not evidence of what it actually changed. |
| N10 | Naming the axis a goal serves does not fully express what settles the goal, who asked it or its relationship to an explicit value. |
| N15 | Counts planted and caught do not establish that the control was capable of failing, was independently constructed or was the control required by the stake. |
| N18 | An authorised adjudication form does not by itself establish that every decision is confined to the authority of the particular research lead. |

I would introduce a coverage ladder:

```text
expressible
→ specified
→ implemented
→ observed in use
→ checked against evidence
→ independently reproducible
```

The 147 source lookups are valuable evidence for the first stages. They do not establish the later ones.

The 76-register observation is particularly informative: some of the most important distinctions have vocabulary but no demonstrated use in that population.

## 7.3. There are more than three missing pieces

The three marked `no` are the three missing from a particular prior list.

The list itself leaves out several requirements of document 1. Most importantly:

- **The comparison contract.**
- **The complete population of attempted runs.**
- **The warrant joining evidence to conclusion.**
- **The eligibility of a result to count as confirmatory.**
- **The standing of a dependent conclusion after its grounds change.**
- **The procedure's stopping and escalation conditions as checkable transitions.**

Facts and proofs also have unusually little direct treatment in N1–N25, considering the prominence they have in the thirteen things.

N23 gets close to several of these, but naming something by digest and being able to reproduce its meaning are distinct accomplishments.

## 7.4. Expected minus actual is not generally a subtraction

This is an important design issue, not a terminological objection.

Sometimes the gap is numerical:

```text
observed height − predicted height
```

Sometimes it is a set difference:

```text
required inputs − supplied inputs
```

Sometimes it is a logical counterexample:

```text
an observed transition outside the permitted transitions
```

Sometimes it is an equivalence test, an interval, a distributional comparison, a missing witness or a disagreement between interpretations.

The common primitive should be:

```text
compare(expectation, observations, method) → assessment
```

The method must be versioned and pinned where the judgement is to be reproducible.

The output should preserve the actual discrepancy, not just a boolean.

Also distinguish:

```text
met
missed
inconclusive
not exercised
not measured
invalid
```

These are scientific outcomes or dispositions. They should not be collapsed into the compiler's `holds`, `pending` and `fails`.

**A well-formed, fully supported record of a failed prediction should pass every relevant language check.**

If it cannot, the language is protecting the theory.

## 7.5. A measured joint is not the same thing as independence

Document 5 is right to warn that `nothing` is only as strong as its measure. Its use of `nothing` in the independence example in Section 10 nevertheless goes too far unless a particular adequate independence test is supplied.

Several distinct questions are being crowded into *joint*:

1. What is obtainable from the set that is unobtainable from any member?
2. What is obtainable only from the entire set, and from no proper subset?
3. How statistically dependent are the members?
4. How much do the members share a source?
5. What additional evidence does adding a member provide?
6. What becomes possible or visible when the records are combined?

These have different answers.

Suppose three reviewers all copy the same answer from one source. The set may add no new answer at all. It would be dangerously wrong to take that absence of additional content as evidence of independence.

Conversely, two independent measurements can jointly establish a difference that neither measurement establishes alone.

I would retain the HSL vocabulary as a display summary, but make it subordinate to a named measurement:

```text
joint:
    property
    measure
    comparison_sets
    baseline
    conditions
    result
    evidence
```

`single` is a cardinality statement. `not_measured` is an epistemic status. `held` and `nothing` are results under a measure. They are useful together in a summary, but they do not belong to one fundamental mathematical dimension.

## 7.6. The default of three belongs in the research profile, not the grammar

This is where I would be most careful about your second commitment.

I would require a conforming research plan to specify:

```text
diversity:
    default_count: 3
    varies: reader | order | setting
    variations: ...
    held_fixed: ...
    fewer_requires: proof | measurement
```

The count is a minimum by default, not a certificate of adequacy. Three differently named calls with identical inherited state do not earn three independent witnesses.

Nor should an additional declarative read that groups three existing observations be counted as a fourth observation.

For the smaller-set exception, the evidence must establish sufficiency for the particular property, scope and accuracy sought. A proof that two readings determine a particular difference says nothing about whether two suffice to establish the independence of their errors.

Most importantly, the language must be capable of expressing a study of the default itself:

```text
premise three_adds_value
    says: A third varied read improves detection over two
          for this class of errors.

expect comparison
    improvement: at least 5 percentage points

against:
    upper confidence bound below 5 percentage points
```

The actual numerical criterion would be a research choice, fixed in advance.

A result against that premise must be admissible without first securing an exception to the premise being investigated. The comparison study can collect three reads and score the effects of subsets.

I would apply the same discipline to relationality itself:

- **As a language design:** everything can be described relationally.
- **As an empirical theory:** particular relational structures are claimed to explain particular phenomena.
- **As a mathematical result:** under named definitions, a theorem may establish a necessary relation.

The first is a representational choice. It cannot be empirical evidence for the second.

If treating reader and read as one is a definition, acknowledge that it is a definition. If it predicts that continuity of a reader is fully captured by the recorded chain of reads, state that separately and let observations count against it.

The grammar must allow an investigator to discover that an unrecorded state affects the next reading.

## 7.7. A fresh reader needs a stronger account than a missing link

The present sources contain several relationships that resemble continuation:

- previous signed row;
- parent thought;
- output of a prior call;
- retry with feedback;
- segment lifecycle.

They are different relationships.

I would distinguish:

```text
continues: earlier_read
uses: earlier_read.output
responds_to: earlier_statement
author_history: earlier_signed_row
```

And in the continuation itself:

```text
inherited: ...
discarded: ...
lost_if_removed: ...
evidence: ...
```

`fresh` should always have a boundary. A model is not fresh with respect to its training merely because a conversation was restarted. A human is not fresh with respect to a study they helped design because they were handed a clean sheet.

Similarly, the absence of a continuation record means *unknown* unless the run procedure supplies evidence of a reset.

## 7.8. Your trace is not a complete research record

This is probably the most consequential operational gap in the entire collection.

Document 8 explicitly states that a thought which never reaches an action can leave no durable trace. It also states that independently valid traces can be omitted from a collection without detection by that collection alone.

Your research process explicitly needs to discover runs that died, stopped, never completed, were unexpectedly cheap or never produced evidence.

These requirements cannot be satisfied by the action-anchored trace alone.

I would keep the agent's trace lifecycle intact and introduce an independent **research attempt register**.

A minimal register records:

```text
planned
started
completed
failed
interrupted
cancelled
unaccounted_for
```

Each attempt refers to the frozen specification. Each terminal disposition is accounted for. A completed attempt can refer to one or more traces. A failed attempt need not retain private intermediate reasoning.

An independently maintained scheduler receipt or other external record can corroborate that the attempt started and what resources it consumed.

This attacks two of your historical mistakes directly:

- `M-CHEAPER-THAN-ITS-PRICE`
- `M-STALE-STANDING-VIEW`

It also gives the computer the denominator it needs to report all the results, including those that failed.

A collection of successful receipts cannot establish how many attempts there were.

## 7.9. The phrase “nothing ever gets rubbed out” conflicts with trace erasure

Document 1 promises permanent history. Document 8 specifies legitimate erasure, withdrawal and consent-related deletion.

You need a distinction between:

- preservation of the history of a research claim and its standing;
- retention of the underlying evidence bytes;
- permission to disclose those bytes.

These have different lifetimes.

A conclusion whose evidence has been lawfully erased may remain historically recorded, where permitted, while becoming impossible for a new verifier to reproduce.

The language must be able to say that honestly. It must not continue printing the old evidential standing merely because the digest survives.

## 7.10. Your notion of a fact is too strong

Document 1 says that when two measurements match, you have a fact.

Two independently implemented instruments agreeing is stronger evidence than one. Two runs agreeing is useful evidence of repeatability. Neither establishes that the right quantity was measured.

Both instruments may implement the same mistaken definition. Both runs may use the same damaged input. Both records may be manufactured.

I would call the first retained object an **observation**. Fact would be a standing earned under a specified evidential standard.

This lets you say:

```text
observed
replicated
independently corroborated
disputed
no longer supported
```

without changing the recorded observation.

It also preserves the human's actual responsibility: to decide what standards of evidence the pursuit will demand, without acquiring the power to decide what the instrument returned.

---

# 8. What I would keep from each existing system

I would not start again.

| Existing work | Keep as authoritative for | Change or add |
|---|---|---|
| **HSL** | Cuts, scoped claims, composition, evidence obligations, explicit unmeasured states | Generalise the read, distinguish specification from occurrence, make measures addressable |
| **HRL** | Norms, derived expectations, case generation, executable checking | Move agent-specific vocabulary into profiles; add authority and value references |
| **`.ks`** | Friendly authoring syntax, executable predictions, practical research vocabulary | Make it a surface of the common language rather than an independent source of stakes |
| **Context policy** | The instrument's actual context rules | Resolve by versioned reference; generate applicable research projections |
| **Context manifest** | The instrument's report of call context | Add a defined correspondence to the research occurrence and expose verification limits |
| **Trace** | Agent-native events and execution evidence | Supply prospective occurrence bindings; retain its specialised lifecycle |
| **CEG** | Signing, governance and changes of standing | Admit the necessary research payloads without duplicating their scientific semantics |

Two particularly useful inventions in these documents deserve to survive the consolidation:

1. **HSL's explicit word for something not measured.**
2. **HRL's generation of expectations and multiple checks from the same rule.**

The first prevents an omission from looking like a result. The second reduces drift between what is specified and what is tested.

But I would add an independent check of the generated expectations against deliberately constructed cases. A generator, an oracle and a test suite derived from the same mistaken interpretation can agree perfectly.

The process's requirement for an independently made instrument applies to its own language machinery too.

### The first piece I would build

Not the complete language. Not another comprehensive composite.

I would build this narrow vertical slice:

```text
one premise
one frozen read specification
one frozen composition specification
one executable comparison
three varied observations
one independently checkable occurrence binding
one failed prediction
one conclusion
one withdrawal of a supporting observation
```

Make the independent verifier reproduce the failed prediction, then correctly revise the conclusion's standing after the withdrawal.

That slice exercises nearly every architectural decision that matters.

---

# 9. A cheap test that could show this recommendation is wrong

You can test the language architecture before implementing a compiler.

I would make the choice of language your next research pursuit.

## The stake

> A single composable language with progressive disclosure reduces the effort required to express and audit a research procedure, compared with separate pursuit, situation and trace languages, without increasing errors that confuse the standing of statements.

Build two paper prototypes.

- **A:** the common language proposed above.
- **B:** separate pursuit, situation and trace notations, with explicit references between them.

Give them the same vocabulary where possible, equivalent expressive power, equally polished examples and the same amount of introductory instruction. Otherwise you will be testing the quality of the documentation.

## The tasks

Use eight people unfamiliar with the designs if available, and a separate set of fresh agent sessions. Treat the people and agent results separately.

Counterbalance the order in which they see the designs. Give them equivalent but different examples.

Ask them to:

1. Write a simple blind-review procedure.
2. Add an expected individual result and an expected joint.
3. Work out what a supplied record actually establishes.
4. Discover a deliberately missing attempt.
5. Discover that an expectation was amended after an outcome was known.
6. Withdraw one supporting observation and identify what must be reconsidered.
7. Transfer the pattern to a different domain, such as instrument calibration.

Include at least one case in which every individual read passes its test but the joint fails.

## What to count

| Measure | What it tests |
|---|---|
| Time to first useful, true statement | Beginner accessibility |
| Time to complete later layers | Progressive disclosure |
| Number of definitions looked up | Mental overhead |
| Repeated descriptions of the same relation | Compression |
| Errors distinguishing expected from observed | Scientific integrity |
| Errors distinguishing authorised from established | Governance |
| Missed joint failures and missing attempts | Relational adequacy |
| Performance on the unfamiliar task | Transfer by analogy |

Have the work scored against predetermined answers by someone who does not know which design you favour.

## What would make me abandon A

I would freeze a rule along these lines before the exercise:

- If A produces materially more errors confusing prediction, observation, conclusion or authority, reject it in its present form, regardless of speed.
- If B is at least 20% faster on the later tasks for most participants, with no loss in correctness, prefer B.
- If A does well on authoring but poorly on auditing, test C: a shared declaration language and a distinct occurrence language.
- If the results are mixed or too sparse, record the test as inconclusive.

The percentages are proposed decision thresholds for a cheap design experiment, not statistical claims about a population.

I would also ask participants afterward to explain how to express a new kind of statement without looking at the documentation. Their mistakes will tell you where the analogy actually breaks.

The strongest evidence for one language would not be that beginners liked it. It would be that, having learned how to state an expectation for one read, they correctly predict how to state an expectation for a set, a check, a diagnosis and an amended procedure.

---

# Final judgement

The deepest commonality in your material is not that everything can be put into a graph, nor that everything can be called a read.

It is that **a statement can become the subject of another statement without losing the conditions under which it was made**.

A goal can be examined against a value. A rule can be examined against its authority. An observation can be examined against a stake. A conclusion can be examined against its grounds. A diagnosis can be examined by another experiment. The procedure itself can become the thing being studied.

That recursion is the reason to have one language.

The different things that make those statements warranted are the reason to have several schemas, independent records and bounded authorities.

I would make the following the founding rule of the language:

> **Say what you mean, say what kind of saying it is, and say what would entitle someone else to accept it. Where it is a prediction, say what would defeat it. Where it is a decision, say what gives you the power to make it. Where it is a reading, preserve the conditions under which it was obtained.**

Then make the language itself answer to that rule.

In particular, give it a conformance example in which the theory is wrong, the researchers disagree, the human cannot change the result, the evidence remains open to inspection, and the entire record passes every check.

**That should be one of the first examples the language is required to accept.**