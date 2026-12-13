//! Update grammar terms to use short grammar words as unique translations.
//!
//! Grammar words translate to grammar words, not nouns:
//! - ka → "ob" (object marker, not "accusative")
//! - ksuh → "def" (declarative marker, not "factual declarative mood")
//! - etc.

use super::*;
use std::collections::HashMap;

/// **emend**, Pyac identifier `mruk hrum`: *"make improvements or corrections
/// to"*. Rewrites the unique translations of grammar-word entries to their
/// short grammar words.
pub(super) fn emend_grammar_unique(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(instructionalMessage().into());
    }
    
    let dictionary_dir = Path::new(&args[1]);
    
    // Define short grammar word translations for GRAMMAR WORDS only
    // Root words (content words) should use their proper English translations from the dictionary
    let grammar_words: HashMap<&str, &str> = [
        // Case markers (grammar words) - core cases already have short uniques
        ("ka", "ob"),           // object/accusative case marker
        ("na", "nom"),          // nominative case marker
        ("ti", "gen"),          // genitive case marker
        ("ma", "to"),           // destination case marker (preposition)
        ("so", "from"),         // source case marker (preposition)
        ("ga", "at"),           // way/location case marker (preposition)
        ("swih", "as"),         // essive case marker (preposition)
        ("yu", "by"),           // instrumental case marker (preposition)
        ("ye", "poss"),         // possessive marker
        
        // Secondary case markers - English grammar equivalents
        ("yi", "unto"),         // dative case (direction towards)
        ("da", "adverbial"),    // adpositional case (conflict: adv taken by vyah)
        ("we", "via"),          // vialis case (route along which motion proceeds)
        ("te", "where"),        // location case (place where action occurs)
        ("de", "each"),         // distributive case (per or each)
        ("pwih", "from-under"), // ablative case (movement away from under)
        ("sii", "than"),        // superlative case (thing compared against; tone variant: si7)
        ("vwih", "lacking"),    // evitative case
        ("dzih", "owned"),      // possessed case (thing possessed)
        ("gvih", "to-recipient"),// pegative case (recipient)
        ("sai", "with-accompaniment"),// associative case (tone variant: sa7)
        ("tai", "toward"),      // locative-directional case (motion w.r.t. place; tone variant: ta7)
        ("txih", "from-state"), // exessive case (change away from state)
        ("vyah", "adv"),        // adverbial case
        ("pwah", "for"),        // benefactive case (for whose benefit)
        ("nwah", "evidence"),   // evidential case (source of information)
        ("twah", "out"),        // elative case (movement out of)
        ("jlah", "from-index"), // sequence source case (origin in sequence)
        ("bvah", "without"),    // abessive case (lack or absence)
        ("dvah", "near"),       // adessive case (adjacent location)
        ("fyuh", "max"),        // limit destination case (upper bound)
        ("kwuh", "min"),        // limit source case (lower bound)
        ("fwuh", "to-index"),   // sequence destination case (endpoint in sequence)
        ("nyeh", "init"),       // initiative case (participant who initiates)
        ("lweh", "whither"),    // allative case (movement onto/to adjacency)
        ("greh", "around"),     // centric case (thing around which arranged)
        ("zreh", "exo"),        // exocentric case
        ("pxeh", "part"),       // partitive case (object affected partially)
        ("ryoh", "along-with"), // prosecutive case (movement along)
        ("pwoh", "by-index"),   // sequence way case (manner/path through sequence)
        ("twoh", "quote"),      // quotative case (material being quoted)
        ("lwoh", "at-place"),   // locative case (place where action occurs)
        ("dwoh", "how-much"),   // quantity way case (manner of quantity measurement)
        ("tloh", "mult"),       // multiplicative case (multiplicative aspect/frequency)
        ("pxoh", "prol"),       // prolative case
        ("dxoh", "modal"),      // modal case (ability/intention/necessity)
        ("tsiih", "ante"),      // antessive case (spatial relation preceding; tone variant: tsi7h)
        ("tsiuh", "post"),      // postpositional case (expressed by postposition; tone variant: tsi2h)
        
        // Mood markers (grammar words) - core moods already have short uniques
        ("li", "ya"),           // realis mood marker (changed from 'real' per agreement)
        ("ksuh", "def"),        // declarative mood marker
        
        // Secondary mood markers - English grammar equivalents
        ("si", "may"),          // epistemic mood (speaker's degree of confidence)
        ("ri", "ask"),          // interrogative mood (clause as question)
        ("di", "tell"),         // directive mood (directing hearer to act)
        ("mu", "promise"),      // commissive mood (promises/threats)
        ("tu", "must"),         // deontic mood (obligation/permission)
        ("lu", "guess"),        // speculative mood (guess about what may be)
        ("cu", "if"),           // conditional mood (signifies something conditional)
        ("ru", "forbid"),       // prohibitive mood (forbidding the event)
        ("lo", "will"),         // volitive mood (speaker's will that event occur)
        ("n6", "see"),          // sensory evidential mood (based on speaker's senses)
        ("t6", "assert"),       // affirmative mood (proposition holds)
        ("cyih", "deliberate"), // deliberative mood (reasoning through question)
        ("byih", "bless"),      // benedictive mood (blessing/good wish)
        ("gyih", "general"),    // gnomic mood (general truth)
        ("pii", "propose"),     // propositive mood (proposing course of action; tone variant: pi7)
        ("mwih", "allow"),      // permissive mood (granting permission)
        ("rwih", "beg"),        // precative mood (request/entreaty)
        ("dwih", "want"),       // desiderative mood (desire for event)
        ("jwih", "command"),    // jussive mood (third-person command)
        ("psih", "wish"),       // optative mood (wish for event)
        ("zlih", "unreal"),     // irrealis mood (indicates irrealis)
        ("pcih", "order"),      // imperative mood (command)
        ("tcih", "let's"),      // hortative mood (encouraging hearer, weaker than command)
        ("dyah", "warn"),       // admonitive mood (warning against something)
        ("swuh", "assume"),     // assumptive mood (assumption speaker makes)
        ("twuh", "dubious"),    // dubitative mood (uncertain/doubted)
        ("pruh", "curse"),      // imprecative mood (curse/malediction)
        ("tseh", "possible"),   // potential mood (possibility/potentiality)
        ("pceh", "fear-anxious"),// apprehensive mood (fear event may occur)
        ("nwoh", "actual"),     // eventive mood (event actually occurring)
        ("siu", "need"),        // necessitative mood (event must occur; tone variant: si2)
        ("kcuih", "infer"),     // inductive mood (conclusion from observations; tone variant: kcu7h)
        
        // Gender markers - English grammar equivalents
        ("ji", "fem"),          // feminine gender/noun class
        ("ne", "masc"),         // masculine gender/noun class
        ("qe", "star"),         // star gender (stars)
        ("zo", "beast"),        // zoic gender (animals; conflict: animal taken)
        ("y6", "art"),          // artistic gender (works of art)
        ("qyih", "living"),     // animate gender (living beings)
        ("bwih", "wise"),       // wise gender (wisdom/sound judgment)
        ("vlih", "stone"),      // mineral gender (minerals/stones)
        ("gjih", "galaxy"),     // galaxy gender (galaxies)
        ("nrih", "human"),      // anthropic gender (human beings)
        ("bxih", "universe"),   // universe gender (universes)
        ("gxih", "common"),     // common gender (mixed masculine/feminine)
        ("pyah", "love"),       // love gender (affections/bonds)
        ("nwuh", "study"),      // research gender (inquiries/studies)
        ("kcuh", "choice"),     // choice gender (selection among alternatives)
        ("sleh", "plant"),      // vegetal gender (plants)
        ("xleh", "vehicle"),    // vehicle gender (vehicles)
        ("bjeh", "place"),      // locality gender (places/locations)
        ("piu", "planet"),      // planetary gender (planets; tone variant: pi2)
        ("cloh", "rational"),   // rational gender (beings capable of reason)
        ("sr6h", "abstract"),   // abstract gender (abstract concepts)
        ("nriih", "inanim"),    // inanimate gender (non-living things; tone variant: nri7h)
        
        // Aspect markers - English grammar equivalents
        ("xi", "habitual"),     // habitual aspect
        ("fa", "done"),         // perfective aspect (completed whole)
        ("za", "begin"),        // inchoative aspect (beginning of action)
        ("qa", "stop"),         // cessative aspect (cessation of action)
        ("me", "ongoing"),      // imperfective aspect
        ("go", "universal"),    // gnomic aspect (generally true; conflict: general taken by gyih)
        ("tyih", "backward"),   // retrospective aspect (viewing from standpoint)
        ("pfih", "ing"),        // progressive aspect
        ("swah", "brief"),      // semelfactive aspect (single brief action)
        ("rwah", "about-to"),   // prospective aspect (about to happen)
        ("lyeh", "endless"),    // atelic aspect (no inherent endpoint)
        ("mweh", "finish"),     // completive aspect (carried through)
        ("dweh", "momentarily"),// delimitative aspect (lasting briefly; conflict: briefly taken)
        ("pseh", "celestial"),  // planetary aspect (astrology; conflict: astral taken)
        ("tfeh", "goal-directed"),// telic aspect (directed toward endpoint)
        ("mreh", "instant"),    // momentane aspect (instantaneous)
        ("tau", "keep-on"),     // continutive aspect (continuing action; tone variant: ta2; conflict: continuing taken)
        ("rau", "repeated"),    // frequentative aspect (frequent/repeated; tone variant: ra2)
        
        // Tense markers - English grammar equivalents
        ("ki", "past"),         // past tense
        ("bi", "intend"),       // future tense (conflict: will taken by lo)
        ("ra", "is"),           // present tense
        ("s6", "tomorrow"),     // crastinal tense (day after)
        ("vrih", "chronicle-narrative"),// historic tense (narrating past events; conflict: narrative taken)
        ("dxah", "long-ago"),   // remote past tense
        ("gweh", "soon"),       // soon future tense (immediate future)
        ("tleh", "previous-day"),// hesternal tense (day before; conflict: yesterday taken)
        ("cleh", "recently"),   // recent past tense (conflict: immediate-past taken)
        ("dleh", "today"),      // hodiernal tense (today)
        ("tliih", "distant-future"),// remote future tense (tone variant: tli7h; conflict: later taken)
        
        // Context markers - English grammar equivalents
        ("pi", "on-surface"),   // surface context
        ("pa", "personal"),     // person context
        ("xa", "in-discourse"), // discourse context
        ("nu", "inside"),       // interior context
        ("se", "temporal"),     // time context
        ("ce", "below"),        // under context
        ("to", "local"),        // space context
        ("co", "group"),        // social context
        ("ro", "status"),       // state context
        ("kfuh", "sequence-order"),// sequence context (conflict: order taken by pcih)
        ("pweh", "amount"),     // quantity context
        ("dzeh", "bound"),      // limit context
        
        // Number markers - English grammar equivalents
        ("pu", "many"),         // plural number (conflict: plural taken)
        ("po", "several"),      // paucal number (few; conflict: few taken)
        ("fyih", "point"),      // floating point number (significand-exponent)
        ("gluh", "single"),     // singulative number
        ("dluh", "pair"),       // dual number
        ("tl6h", "manifold"),   // multal number (conflict: multiple taken)
        ("pc6h", "triple"),     // trial number (trinary)
        
        // Remaining grammar words - batch 1 (30 entries)
        ("wi", "universal-quantifier"), // universal quantifier
        ("fi", "return"),       // return trip
        ("ci", "adjective"),    // adjective-former
        ("gi", "name"),         // name-giver
        ("qi", "transitive"),   // transitive
        ("la", "dependent-clause"), // dependent clause
        ("fu", "focus"),        // optical focus point
        ("du", "second"),       // second rank
        ("ke", "question"),     // question marker
        ("pe", "aside"),        // sideward remark
        ("xe", "frequency"),    // frequency
        ("bo", "probable"),     // probable state
        ("jo", "heat"),         // heat up
        ("qo", "radioactivity"),// radioactivity
        ("mi", "1st-obj-pron"), // first-person object pronoun (conflict: me taken)
        ("ni", "infinit-form"), // infinitive form (conflict: infinitive taken)
        ("vi", "verb-affx"),    // verb affix (conflict: verb_affix taken)
        ("ba", "and-or"),       // and/or disjunction (conflict: and_or taken)
        ("ja", "sent-copula"),  // sentence copula (conflict: copula taken)
        ("ku", "excl-or"),      // exclusive-or (conflict: exclusive_or taken)
        ("gu", "singular-num"), // singular number/_um_ (conflict: _um taken)
        ("xu", "prim-obj"),     // primary object (conflict: primary_object taken)
        ("ye", "poss-mark"),    // possessive marker (conflict: possessive_marker taken)
        ("re", "diff-subj"),    // different subject (conflict: different_subject taken)
        ("be", "verb-form"),    // verb form (conflict: verbal taken)
        ("ge", "power-agt"),    // power agent (conflict: agent taken)
        ("mo", "incl-1pl-pron"),// inclusive first-person plural pronoun (conflict: inclusive_person taken)
        ("ko", "clause-tail"),  // clause tail (conflict: clause_tail taken)
        ("no", "neg-quant"),    // negatory quantifier (conflict: negatory_quantifier taken)
        ("fo", "final-part"),   // final particle (conflict: final_particle taken)
        
        // Remaining grammar words - batch 2 (30 entries)
        ("p6", "splice"),       // rope splice
        ("ki7", "verb-noun"),   // verbal noun
        ("lyih", "interest"),   // interest
        ("dyih", "hate"),       // hate
        ("xyih", "contrition"), // contrition
        ("fwih", "majestic"),   // majestic
        ("cwih", "hope"),       // hope
        ("di7", "short-term"),  // short term memory
        ("xo", "pre-hodiernal"),// prehodiernal (conflict: prehodiernal taken)
        ("m6", "si-metre"),     // SI metre (conflict: metre taken)
        ("k6", "addressee-rank"),// allocutive agreement (conflict: allocutive_agreement taken)
        ("l6", "agent-trig"),   // agent trigger (conflict: agent_trigger taken)
        ("f6", "epenth-morph"), // epenthetic morpheme (conflict: epenthetic_morpheme taken)
        ("r6", "partialcple"),  // participle (conflict: participle taken)
        ("d6", "ideo-phone"),   // ideophone (conflict: ideophone taken)
        ("myih", "beautifl"),   // beautiful person (conflict: beautiful taken)
        ("kyih", "bcuse"),      // because of (conflict: because taken)
        ("nyih", "inalien-poss"),// inalienable possession (conflict: inalienable_possession taken)
        ("ryih", "evident"),    // evidential (conflict: evidential taken)
        ("jyih", "non-human"),  // non-human (conflict: non_human taken)
        ("vyih", "indir-speech"),// indirect speech (conflict: indirect_speech taken)
        ("ni7", "connect-part"),// connective particle (conflict: connective_particle taken)
        ("kwih", "factive-ev"), // factive evidential (conflict: factive_evidential taken)
        ("nwih", "fresh"),      // neo (conflict: neo taken)
        ("ti7", "past-perf"),   // past perfective (conflict: past_perfective taken)
        ("li7", "-ly-"),        // _ly_ adverbializer (conflict: _ly taken)
        ("gwih", "ignornt"),    // ignorant (conflict: ignorant taken)
        ("ci7", "lumin-intens"),// luminous intensity (conflict: luminous_intensity taken)
        ("bzih", "arbitr"),     // arbitrary decision (conflict: arbitrary taken)
        ("gzih", "tran-verb"),  // transitive verb (conflict: transitive_verb taken)
        
        // Remaining grammar words - batch 3 (30 entries)
        ("plih", "private"),    // private
        ("clih", "cold"),       // cold state
        ("glih", "crowded"),    // crowded
        ("dlih", "def-art"),    // definite article (conflict: definite_article taken)
        ("xlih", "wretched"),   // wretchedness
        ("kfih", "self-conf"),  // self confidence (conflict: self_confidence taken)
        ("tfih", "intensif"),   // intensifier
        ("kcih", "please"),     // please
        ("djih", "sympathy"),   // sympathy
        ("prih", "letter"),     // letter
        ("grih", "gray"),       // gray
        ("drih", "degree"),     // degree
        ("ji7", "-ize-"),       // _ize_ verb former (conflict: _ize taken)
        ("klih", "culpable"),   // guilty (conflict: guilty taken)
        ("tlih", "assert-quant"),// assertive quantifier (conflict: assertive_quantifier taken)
        ("flih", "infer-ev"),   // inferential evidential (conflict: inferential_evidential taken)
        ("blih", "limited"),    // bounded set (conflict: bounded taken)
        ("jlih", "anticlim"),   // anticlimax (conflict: anticlimax taken)
        ("ma7", "amt-subst"),   // amount of substance (conflict: amount_of_substance taken)
        ("bvih", "bin-val"),    // binary value (conflict: binary_value taken)
        ("dvih", "fin-verb"),   // finite verb (conflict: finite_verb taken)
        ("la7", "succ-clause"), // successive clause (conflict: successive_clause taken)
        ("bjih", "former-dec"), // former deceased (conflict: former_deceased taken)
        ("mrih", "polite-reg"), // polite register (conflict: polite_register taken)
        ("krih", "inquisitive"),// curious (conflict: curious taken)
        ("ga7", "-graphy-"),    // _graphy_ noun former (conflict: _graphy taken)
        ("frih", "familar-reg"),// familiar register (conflict: familiar_register taken)
        ("crih", "vis-ev"),     // visible evidential (conflict: visible_evidential taken)
        ("brih", "foundational"),// base (conflict: base taken)
        ("zrih", "formal-reg"), // formal register (conflict: formal_register taken)
        
        // Remaining grammar words - batch 4 (30 entries)
        ("jrih", "patience"),   // patience
        ("kxih", "equanimity"), // equanimity
        ("dxih", "inductance"), // inductance
        ("kyah", "thank"),      // thank
        ("tyah", "indep-clause"),// independent clause (conflict: independent_clause taken)
        ("byah", "language"),   // language admonishment
        ("gyah", "angle"),      // angle
        ("qyah", "preoccup"),   // preoccupation
        ("xyah", "worldwide"),  // worldwide
        ("kwah", "desire"),     // desire
        ("bwah", "spite"),      // malicious treatment
        ("gwah", "nervous"),    // nervous
        ("dwah", "yeah"),       // yeah
        ("zwah", "ambition"),   // ambition
        ("qwah", "unambitious"),// unambitious
        ("ksah", "proximity"),  // proximity
        ("psah", "despair"),    // despair
        ("bzah", "jest"),       // joke-telling
        ("klah", "there"),      // there
        ("pxih", "vindicat"),   // vindication (conflict: vindication taken)
        ("nyah", "we-us"),      // us pronoun (conflict: us taken)
        ("lyah", "alien-poss"), // alienable possession (conflict: alienable_possession taken)
        ("fyah", "phrase-mark"),// phrase marker (conflict: phrase_marker taken)
        ("cyah", "persn"),      // person (conflict: person taken)
        ("cwah", "afterw"),     // after (conflict: after taken)
        ("vwah", "motion-down"),// motion downhill (conflict: motion_downhill taken)
        ("tsah", "demonstr"),   // demonstrative (conflict: demonstrative taken)
        ("plah", "luv"),        // love (conflict: love taken)
        ("tlah", "elect-quant"),// elective quantifier (conflict: elective_quantifier taken)
        ("flah", "counterf-cond"),// counterfactual conditional (conflict: counterfactual_conditional taken)
        
        // Remaining grammar words - batch 5 (30 entries)
        ("blah", "weight"),     // gravitational weight
        ("dlah", "enjoy"),      // enjoy
        ("kfah", "sacrifice"),  // sacrifice
        ("tfah", "proper-noun"),// proper noun (conflict: proper_noun taken)
        ("gjah", "flattering"), // flattering
        ("krah", "pride"),      // pride
        ("prah", "paragraph"),  // paragraph
        ("nrah", "warm"),       // warm
        ("trah", "comp-degree"),// comparative degree (conflict: comparative_degree taken)
        ("frah", "wounded"),    // wounded
        ("crah", "believe"),    // tentative belief
        ("brah", "trap"),       // trap capture
        ("grah", "admirat"),    // admiration (conflict: admiration taken)
        ("zrah", "expiring"),   // expiring
        ("jrah", "pres-particple"),// present participle (conflict: present_participle taken)
        ("vrah", "dissatisf"),  // dissatisfaction (conflict: dissatisfaction taken)
        ("kxah", "ecstatic"),   // ecstatic
        ("gxah", "grand"),      // grand
        ("myuh", "humour"),     // humour
        ("kyuh", "social"),     // social
        ("glah", "healthy"),    // health (conflict: health taken)
        ("pfah", "benefic"),    // beneficial (conflict: beneficial taken)
        ("kcah", "hunger"),     // hungry (conflict: hungry taken)
        ("pcah", "too"),        // also (conflict: also taken by hyac)
        ("le7", "delayed-imp"), // delayed imperative (conflict: delayed_imperative taken)
        ("mrah", "underst"),    // understand (conflict: understand taken)
        ("drah", "satisfi"),    // satisfied (conflict: satisfied taken)
        ("qrah", "curr-rel-mark"),// current relevance marker (conflict: current_relevance_marker taken)
        ("txah", "pron-mark"),  // pronoun marker (conflict: pronoun_marker taken)
        ("bxah", "jaded"),      // blase form (conflict: blase taken)
        
        // Remaining grammar words - batch 6 (30 entries)
        ("cyuh", "doubt"),      // doubt
        ("lwuh", "lazy"),       // lazy
        ("cwuh", "shock"),      // shock
        ("kluh", "confusion"),  // confusion
        ("pluh", "superl-degree"),// superlative degree (conflict: superlative_degree taken)
        ("tluh", "singular"),   // singular
        ("fluh", "example"),    // example
        ("cluh", "ugly"),       // ugly
        ("pfuh", "farewell"),   // farewell
        ("tfuh", "cite-form"),  // citation form (conflict: citation_form taken)
        ("pcuh", "uncertain"),  // uncertainty (conflict: uncertainty taken)
        ("tcuh", "eager"),      // enthusiasm (conflict: enthusiast taken by pyan flas)
        ("mruh", "fool"),       // fool
        ("kruh", "bitter"),     // bitter
        ("nruh", "innocent"),   // innocent
        ("truh", "temp-degree"),// temperature (conflict: temp taken by tric)
        ("cruh", "shame"),      // shame
        ("gruh", "cower"),      // cower
        ("myeh", "ampere"),     // ampere
        ("syeh", "hencefrwrd"), // henceforward (conflict: henceforward taken)
        ("cyeh", "wonder"),     // wonder
        ("nyuh", "trans-num"),  // trans numeral (conflict: trans_numeral taken)
        ("mwuh", "cow-call"),   // moo (conflict: moo taken)
        ("tsuh", "distal-dem"), // distal demonstrative (conflict: distal_demonstrative taken)
        ("sluh", "self-satisf"),// self satisfied (conflict: self_satisfied taken)
        ("bluh", "bool"),       // boolean marker (conflict: boolean taken)
        ("xruh", "hilarios"),   // hilarious (conflict: hilarious taken)
        ("kyeh", "regret"),     // regretted (conflict: regretted taken)
        ("pyeh", "predic"),     // predicative (conflict: predicative taken)
        ("ryeh", "retrosp"),    // retrospective (conflict: retrospective taken)
        
        // Remaining grammar words - batch 7 (30 entries)
        ("dyeh", "dir-obj"),    // direct object (conflict: direct_object taken)
        ("fweh", "filename"),   // filename type
        ("cweh", "humble"),     // humble
        ("vweh", "overwork"),   // overworked (conflict: overworked taken)
        ("kseh", "obsessio"),   // obsession (conflict: obsession taken)
        ("kleh", "dog-tire"),   // dog tired
        ("fleh", "inflectional"),// inflected (conflict: inflect taken by pric flet)
        ("bleh", "benevol"),    // benevolent disposition (conflict: benevolent taken)
        ("kceh", "better"),     // better
        ("nreh", "energy"),     // energy
        ("txeh", "augment"),    // augmentative (conflict: augmentative taken)
        ("myoh", "mid-voice"),  // middle voice (conflict: middle_voice taken)
        ("pyoh", "pass-voice"), // passive voice (conflict: passive_voice taken)
        ("fyoh", "refl-voice"), // reflexive voice (conflict: reflexive_voice taken)
        ("byeh", "byt"),        // byte (conflict: byte taken)
        ("qyeh", "sing-act-vb"),// single action verb (conflict: single_action_verb taken)
        ("kweh", "excl-pers"),  // exclusive person (conflict: exclusive_person taken)
        ("pleh", "privileg"),   // privileged (conflict: privileged taken)
        ("kfeh", "core-benef"), // core benefactive (conflict: core_benefactive taken)
        ("pfeh", "empath-joy"), // empathetic joy (conflict: empathetic_joy taken)
        ("tceh", "same-subj-mark"),// same subject marker (conflict: same_subject_marker taken)
        ("kreh", "savage"),     // cruel (conflict: cruel taken by krac)
        ("preh", "predestined"),// preordained (conflict: preordain taken by hden dzic)
        ("freh", "referent"),   // referential (conflict: referential taken)
        ("creh", "henry-unit"), // henry inductance unit (conflict: henry taken by clin)
        ("breh", "change-event"),// change of event (conflict: change_of_event taken)
        ("dreh", "2nd-lang"),   // second language (conflict: second_language taken)
        ("nyoh", "animat"),     // animated (conflict: animated taken)
        ("ki2", "excess-dur"),  // excessive duration (conflict: excessive_duration taken)
        ("dxeh", "diff-event"), // different event (conflict: different_event taken)
        
        // Remaining grammar words - batch 8 (30 entries)
        ("cyoh", "diminut"),    // diminutive (conflict: diminutive taken)
        ("dyoh", "adaptation"), // adaptation (conflict: adapt taken by htef slan)
        ("mwoh", "melanchol"),  // melancholy (conflict: melancholy taken)
        ("ti2", "elec-current"),// electric current (conflict: electric_current taken)
        ("kloh", "lonely"),     // lonely
        ("dloh", "dollar"),     // dollar
        ("kroh", "charm"),      // charm
        ("nroh", "anger"),      // anger
        ("croh", "fear"),       // fear
        ("xroh", "coworker"),   // coworker
        ("kxoh", "kg-weight"),  // kilogram (conflict: kilogram taken by kwom)
        ("ni2", "impers-vb"),   // impersonal verb (conflict: impersonal_verb taken)
        ("swoh", "sequential-order"),// sequential (conflict: sequential taken by rwoc)
        ("cwoh", "same-event-mark"),// same event marker (conflict: same_event_marker taken)
        ("rwoh", "motion-up"),  // motion uphill (conflict: motion_uphill taken)
        ("ksoh", "carnal"),     // sexual (conflict: sexual taken by hjon)
        ("psoh", "invincibl"),  // invincible (conflict: invincible taken)
        ("bzoh", "-ose-"),      // _ose_ adjective former (conflict: _ose taken)
        ("dzoh", "-oid-"),      // _oid_ adjective former (conflict: _oid taken)
        ("ploh", "pro-sent"),   // pro sentence (conflict: pro_sentence taken)
        ("na2", "-naphthol-"),  // _naphthol_ noun former (conflict: _naphthol taken)
        ("kcoh", "tire"),       // tired (conflict: tired taken)
        ("pcoh", "pointd"),     // pointed (conflict: pointed taken)
        ("mroh", "virtue"),     // moral (conflict: moral taken by myut)
        ("proh", "report-ev"),  // reported evidential (conflict: reported_evidential taken)
        ("troh", "direct-ev"),  // direct evidential (conflict: direct_evidential taken)
        ("broh", "actor-role"), // actor role (conflict: actor_role taken)
        ("groh", "goal-trig"),  // goal trigger (conflict: goal_trigger taken)
        ("droh", "audit-ev"),   // auditory evidential (conflict: auditory_evidential taken)
        ("ks6h", "causativ"),   // causative (conflict: causative taken)
        
        // Remaining grammar words - batch 9 (final, 20 entries)
        ("txi7h", "collective-noun"),// collective noun (conflict: collective_noun taken)
        ("mya7h", "miaow"),     // miaow
        ("dwa2h", "indiffer"),  // indifference (conflict: indifference taken)
        ("cyo2h", "suspicios"), // suspicious (conflict: suspicious taken)
        ("ts6h", "intransit"),  // intransitive (conflict: intransitive taken)
        ("ke2", "-er-"),        // _er_ agent noun former (conflict: _er taken)
        ("ne2", "nth-power"),   // nth power (conflict: nth_power taken)
        ("nr6h", "pat-trig"),   // patient trigger (conflict: patient_trigger taken)
        ("tr6h", "motion-upriv"),// motion upriver (conflict: motion_upriver taken)
        ("fr6h", "-ferous-"),   // _ferous_ adjective former (conflict: _ferous taken)
        ("pyi7h", "applic-voice"),// applicative voice (conflict: applicative_voice taken)
        ("syi7h", "exist-clause"),// existential clause (conflict: existential_clause taken)
        ("ksi7h", "-ist-"),     // _ist_ noun former (conflict: _ist taken)
        ("bvi7h", "distrib-pron"),// distributive pronoun (conflict: distributive_pronoun taken)
        ("pri7h", "pass-particple"),// passive participle (conflict: passive_participle taken)
        ("sri7h", "recip-voice"),// reciprocal voice (conflict: reciprocal_voice taken)
        ("tri7h", "past-pass-part"),// past passive participle (conflict: past_passive_participle taken)
        ("psa7h", "wear-out"),  // wear out (conflict: wear_out taken)
        ("tsa7h", "antipass-voice"),// antipassive voice (conflict: antipassive_voice taken)
        ("psi2h", "-plasty-"),  // _plasty_ noun former (conflict: _plasty taken)
        
        // Clause role markers (grammar words)
        ("ta", "top"),          // topic marker
        ("wu", "voc"),          // vocative marker
        ("je", "agent"),        // agentive case marker
        ("xwih", "pat"),        // patient case marker
        ("rweh", "obl"),        // oblique case marker
        ("gveh", "erg"),        // ergative case marker
        ("bu", "abs"),          // absolutive case marker
        
        // NOTE: Root words are NOT included here:
        // - tlat (word), kwon (dictionary), ryan (translation), nwuk (unique),
        // - do (number), zron (zero), pwoh (index), pcat (understand),
        // - nyif (connotation), rwoc (sequential), hl6n (contact)
        // These should use their proper English translations from the dictionary.
    ].iter().cloned().collect();
    
    // 1. Assemble and parse the current dictionary source.
    let source = foregather_parts_fileDirectory(dictionary_dir)?;
    let mut volume = glyph_informationSource_parser(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Update unique translations for grammar terms.
    let mut updated = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_spelling(&entry.identifier);
        
        // Check if this is a grammar term
        if let Some(short_word) = grammar_words.get(key_str.as_str()) {
            // Update unique_forms to use the short grammar word
            entry.unique_translation.clear();
            entry.unique_translation.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: short_word.to_string(),
                normalized: short_word.to_string(),
            });
            updated += 1;
        }
    }
    
    // 3. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_dictionary(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_computerDataRecord(&dictionary_dir.join(name), body.as_bytes())?;
    }
    
    Ok(json!({
        "command": "fix-grammar-unique",
        "dictionary": args[1],
        "updated": updated,
        "filesWritten": parts.files.len(),
    }))
}

/// **spelling**, Pyac key `jlin` (Open English WordNet 2025 `n:06364852-n`):
/// *"forming words with letters according to the principles underlying
/// accepted usage"*. Converts a key (slice of u16) to its Pyac spelling; a
/// word that does not decode falls back to hex.
fn key_to_spelling(key: &[u16]) -> String {
    key.iter()
        .map(|&word| {
            let mut buffer = [0u8; 8];
            match pyac_vliw_core::word_code::decode_tone_approximation(word, &mut buffer) {
                Ok(len) => String::from_utf8_lossy(&buffer[..len]).to_string(),
                Err(_) => format!("{:04x}", word),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}