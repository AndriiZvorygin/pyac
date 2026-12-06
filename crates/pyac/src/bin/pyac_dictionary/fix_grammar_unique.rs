//! Update grammar terms to use short grammar words as unique translations.
//!
//! Grammar words translate to grammar words, not nouns:
//! - ka → "ob" (object marker, not "accusative")
//! - ksuh → "def" (declarative marker, not "factual declarative mood")
//! - etc.

use super::*;
use std::collections::HashMap;

pub(super) fn fix_grammar_unique(args: &[String]) -> Result<Value, Box<dyn std::error::Error>> {
    if args.len() != 2 {
        return Err(usage().into());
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
        
        // Secondary case markers - proper abbreviation style (like lang for language)
        ("yi", "dat-cas"),      // dative case
        ("da", "adv-cas"),      // adpositional case
        ("we", "vial-cas"),     // vialis case
        ("te", "loc-cas"),      // location case
        ("de", "dist-cas"),     // distributive case
        ("pwih", "abl-cas"),    // ablative case
        ("sii", "sup-cas"),     // superlative case (tone variant: si7)
        ("vwih", "evit-cas"),   // evitative case
        ("dzih", "poss-cas"),   // possessed case
        ("gvih", "pen-cas"),    // pegative case
        ("sai", "assoc-cas"),   // associative case (tone variant: sa7)
        ("tai", "loc-dir-cas"), // locative-directional case (tone variant: ta7)
        ("txih", "exes-cas"),   // exessive case
        ("vyah", "advb-cas"),   // adverbial case
        ("pwah", "benef-cas"),  // benefactive case
        ("nwah", "evid-cas"),   // evidential case
        ("twah", "elat-cas"),   // elative case
        ("jlah", "seq-src-cas"),// sequence source case
        ("bvah", "abes-cas"),   // abessive case
        ("dvah", "ades-cas"),   // adessive case
        ("fyuh", "lim-dest-cas"),// limit destination case
        ("kwuh", "lim-src-cas"),// limit source case
        ("fwuh", "seq-dest-cas"),// sequence destination case
        ("nyeh", "init-cas"),   // initiative case
        ("lweh", "all-cas"),    // allative case
        ("greh", "cent-cas"),   // centric case
        ("zreh", "exo-cas"),    // exocentric case
        ("pxeh", "part-cas"),   // partitive case
        ("ryoh", "prosec-cas"), // prosecutive case
        ("pwoh", "seq-way-cas"),// sequence way case
        ("twoh", "quot-cas"),   // quotative case
        ("lwoh", "loc-pl-cas"), // locative-place case
        ("dwoh", "quant-way-cas"),// quantity way case
        ("tloh", "mult-cas"),   // multiplicative case
        ("pxoh", " prol-cas"),  // prolative case
        ("dxoh", "mod-cas"),    // modal case
        ("tsiih", "ante-cas"),  // antessive case (tone variant: tsi7h)
        ("tsiuh", "post-cas"),  // postpositional case (tone variant: tsi2h)
        
        // Mood markers (grammar words) - core moods already have short uniques
        ("li", "real"),         // realis mood marker
        ("ksuh", "def"),        // declarative mood marker
        
        // Secondary mood markers - proper abbreviation style
        ("si", "epi-moo"),      // epistemic mood
        ("ri", "int-moo"),      // interrogative mood
        ("di", "dir-moo"),      // directive mood
        ("mu", "com-moo"),      // commissive mood
        ("tu", "deon-moo"),     // deontic mood
        ("lu", "spec-moo"),     // speculative mood
        ("cu", "cond-moo"),     // conditional mood
        ("ru", "proh-moo"),     // prohibitive mood
        ("lo", "vol-moo"),      // volitive mood
        ("n6", "sens-moo"),     // sensory evidential mood
        ("t6", "aff-moo"),      // affirmative mood
        ("cyih", "delib-moo"),  // deliberative mood
        ("byih", "benev-moo"),  // benedictive mood
        ("gyih", "gnom-moo"),   // gnomic mood
        ("pii", "prop-moo"),    // propositive mood (tone variant: pi7)
        ("mwih", "perm-moo"),   // permissive mood
        ("rwih", "prec-moo"),   // precative mood
        ("dwih", "desir-moo"),  // desiderative mood
        ("jwih", "juss-moo"),   // jussive mood
        ("psih", "optat-moo"),  // optative mood
        ("zlih", "irreal-moo"), // irrealis mood
        ("pcih", "imper-moo"),  // imperative mood
        ("tcih", "hort-moo"),   // hortative mood
        ("dyah", "admon-moo"),  // admonitive mood
        ("swuh", "assum-moo"),  // assumptive mood
        ("twuh", "dubit-moo"),  // dubitative mood
        ("pruh", "imprec-moo"), // imprecative mood
        ("tseh", "pot-moo"),    // potential mood
        ("pceh", "appreh-moo"), // apprehensive mood
        ("nwoh", "event-moo"),  // eventive mood
        ("siu", "necess-moo"),  // necessitative mood (tone variant: si2)
        ("kcuih", "induct-moo"),// inductive mood (tone variant: kcu7h)
        
        // Gender markers - proper abbreviation style
        ("ji", "fem-gen"),      // feminine gender
        ("ne", "masc-gen"),     // masculine gender
        ("qe", "star-gen"),     // star gender
        ("zo", "zoic-gen"),     // zoic gender
        ("y6", "art-gen"),      // artistic gender
        ("qyih", "anim-gen"),   // animate gender
        ("bwih", "wise-gen"),   // wise gender
        ("vlih", "stone-gen"),  // mineral gender
        ("gjih", "galaxy-gen"), // galaxy gender
        ("nrih", "human-gen"),  // anthropic gender
        ("bxih", "univ-gen"),   // universe gender
        ("gxih", "common-gen"), // common gender
        ("pyah", "love-gen"),   // love gender
        ("nwuh", "research-gen"),// research gender
        ("kcuh", "choice-gen"), // choice gender
        ("sleh", "veg-gen"),    // vegetal gender
        ("xleh", "vehicle-gen"),// vehicle gender
        ("bjeh", "local-gen"),  // locality gender
        ("piu", "planet-gen"),  // planetary gender (tone variant: pi2)
        ("cloh", "rational-gen"),// rational gender
        ("sr6h", "abstract-gen"),// abstract gender
        ("nriih", "inanim-gen"),// inanimate gender (tone variant: nri7h)
        
        // Aspect markers - proper abbreviation style
        ("xi", "habit-asp"),    // habitual aspect
        ("fa", "perf-asp"),     // perfective aspect
        ("za", "inch-asp"),     // inchoative aspect
        ("qa", "cess-asp"),     // cessative aspect
        ("me", "imp-asp"),      // imperfective aspect
        ("go", "gnom-asp"),     // gnomic aspect (conflict: general taken)
        ("tyih", "retrosp-asp"),// retrospective aspect
        ("pfih", "prog-asp"),   // progressive aspect
        ("swah", "semelf-asp"), // semelfactive aspect
        ("rwah", "prospect-asp"),// prospective aspect
        ("lyeh", "atelic-asp"), // atelic aspect
        ("mweh", "complet-asp"),// completive aspect
        ("dweh", "delimit-asp"),// delimitative aspect
        ("pseh", "planet-asp"), // planetary aspect
        ("tfeh", "telic-asp"),  // telic aspect
        ("mreh", "moment-asp"), // momentane aspect
        ("tau", "continu-asp"), // continutive aspect (tone variant: ta2)
        ("rau", "frequ-asp"),  // frequentative aspect (tone variant: ra2)
        
        // Tense markers - proper abbreviation style
        ("ki", "pas-ten"),      // past tense
        ("bi", "fut-ten"),      // future tense
        ("ra", "pres-ten"),     // present tense
        ("s6", "crastin-ten"),  // crastinal tense (day after)
        ("vrih", "annal-ten"),  // historic tense (conflict: annalistic taken)
        ("dxah", "remote-ten"), // remote past tense
        ("gweh", "soon-ten"),   // soon future tense (immediate future)
        ("tleh", "hestern-ten"),// hesternal tense (day before)
        ("cleh", "imm-past-ten"),// recent past tense (conflict: immediate-past taken)
        ("dleh", "hodiern-ten"),// hodiernal tense (today)
        ("tliih", "fut-remote-ten"),// remote future tense (tone variant: tli7h)
        
        // Context markers - proper abbreviation style
        ("pi", "surf-con"),     // surface context
        ("pa", "pers-con"),     // person context
        ("xa", "disc-con"),     // discourse context
        ("nu", "inter-con"),    // interior context
        ("se", "temp-con"),     // time context
        ("ce", "under-con"),    // under context
        ("to", "space-con"),    // space context
        ("co", "social-con"),   // social context
        ("ro", "state-con"),    // state context
        ("kfuh", "seq-con"),    // sequence context
        ("pweh", "quant-con"),  // quantity context
        ("dzeh", "limit-con"),  // limit context
        
        // Number markers - proper abbreviation style
        ("pu", "plu-num"),      // plural number (conflict: many taken)
        ("po", "paucal-num"),   // paucal number
        ("fyih", "float-num"),  // floating point number
        ("gluh", "singul-num"), // singulative number
        ("dluh", "dual-num"),   // dual number
        ("tl6h", "multal-num"), // multal number (conflict: manifold taken)
        ("pc6h", "trial-num"),  // trial number (trinary)
        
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
    let source = assemble_parts_directory(dictionary_dir)?;
    let mut volume = parse_glyph_source(&source)
        .map_err(|error| io::Error::other(format!("parse glyph source: {error}")))?;
    
    // 2. Update unique translations for grammar terms.
    let mut updated = 0usize;
    for entry in &mut volume.entries {
        let key_str = key_to_string(&entry.key);
        
        // Check if this is a grammar term
        if let Some(short_word) = grammar_words.get(key_str.as_str()) {
            // Update unique_forms to use the short grammar word
            entry.unique_forms.clear();
            entry.unique_forms.push(pyac::dictionary::LexicalForm {
                language: "en".to_string(),
                surface: short_word.to_string(),
                normalized: short_word.to_string(),
            });
            updated += 1;
        }
    }
    
    // 3. Re-apportion into the new glyph source tree and write it back.
    let parts = pyac::dictionary::apportion_volume(&volume)
        .map_err(|error| io::Error::other(format!("apportion: {error}")))?;
    fs::create_dir_all(dictionary_dir)?;
    for (name, body) in &parts.files {
        atomic_write(&dictionary_dir.join(name), body.as_bytes())?;
    }
    
    Ok(json!({
        "command": "fix-grammar-unique",
        "dictionary": args[1],
        "updated": updated,
        "filesWritten": parts.files.len(),
    }))
}

/// Convert a key (slice of u16) to its string representation.
fn key_to_string(key: &[u16]) -> String {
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