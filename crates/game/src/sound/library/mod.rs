//! Every sound in the game, each a recipe rendered from layers and kept
//! dark and dry: struck bone, wood and metal are banks of decaying modes;
//! strings are plucked; air, cloth and stone are pink and brown noise in
//! steep bands; the living have voices, a pulsed throat through formants.
//! Nothing hisses: every recipe is cut off steeply well below 8 kHz. Each
//! sound has several variants from different seeds; the dice also nudge
//! pitches, timings and balances, so no two variants are alike.
//!
//! Beside the sounds that play once are the beds that go round and round
//! under them, the dungeon's own noise and the Town's (see [`LoopId`]).

mod altars;
mod ambience;
mod blows;
mod bosses;
mod combat;
mod creatures;
mod drake;
mod enchants;
mod finds;
mod flasks;
mod golem;
mod ground;
mod grub;
mod handling;
mod hurts;
mod magic;
mod materials;
mod mimic;
mod mourner;
mod props;
mod rest;
mod reward;
mod score;
mod skills;
mod town;
mod traits;
mod traps;
mod world;

use super::dsp::{Dice, finish};
pub use ambience::{LOOP_RATE, LoopId};
use ambience::{chain, drip, moan, settle, skitter};
use bosses::*;
#[cfg(test)]
pub(crate) use combat::WHIRL_PEAK;
use combat::*;
use creatures::*;
use enchants::*;
use magic::*;
use props::*;
use rest::*;
use reward::*;
use skills::*;
#[cfg(test)]
pub(crate) use skills::{MASTER_PEAK, PALM_PEAK};
use town::*;
use traits::*;
use world::*;
#[cfg(test)]
pub(crate) use world::{GATE_HOME, LEVER_DOWN, UNBARRED_HOME};

/// A sound the game can play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SoundId {
    /// The player's swing with a quick weapon.
    SwingLight,
    /// The player's swing with a mace or a great axe.
    SwingHeavy,
    /// A swing that met nothing: the follow-through.
    Miss,
    /// A blow landing on a skeleton.
    HitBone,
    /// A blow landing on a ghoul or a rat.
    HitFlesh,
    /// A blow landing on a brute's or a lord's armour.
    HitArmour,
    /// The low end under a heavy blow.
    Thump,
    BowDraw,
    BowRelease,
    /// An arrow striking a body (played with the body's own hit).
    ArrowImpact,
    /// An arrow striking stone and clattering down.
    ArrowWall,
    /// Gathering a spell.
    Cast,
    /// A bolt leaving the hand.
    BoltRelease,
    /// A bolt bursting where it lands.
    BoltBurst,
    /// A cast with no mana behind it.
    Fizzle,
    NoticeSkeleton,
    NoticeGhoul,
    NoticeBrute,
    NoticeLord,
    /// A skeleton drawing back to strike.
    TellSkeleton,
    /// A ghoul drawing back to strike.
    TellGhoul,
    /// A brute or a lord drawing back to strike.
    TellHeavy,
    DeathSkeleton,
    DeathGhoul,
    DeathBrute,
    DeathLord,
    PlayerHurt,
    PlayerDeath,
    /// Drinking a potion.
    Drink,
    ChestOpen,
    /// Something snatched up: what the volume is judged by. (A thing taken is
    /// heard as what it is made of, the `Handle` sounds.)
    PickUp,
    Footstep,
    /// Going down the stairs.
    Stairs,
    /// A secret door grinding open.
    SecretDoor,
    /// Something that cannot be done: the way down sealed, the pack full.
    Deny,
    /// A blow taken on the player's raised weapon or shield.
    Block,
    /// A blow parried: a bright, sharp ring of steel turning steel.
    Parry,
    /// The player's guard beaten down.
    GuardBreak,
    /// Going up a level: a low bronze bell and a rising bloom over it.
    LevelUp,
    /// Old wood smashed: a barrel, a crate, a chair, a table, a bookshelf.
    WoodSmash,
    /// An urn shattering into shards.
    ClaySmash,
    /// A blow on old wood that holds.
    WoodKnock,
    /// A drop of water falling into a pool.
    Drip,
    /// Stone settling somewhere far off, and what it shakes loose.
    Settle,
    /// A length of chain shifting on its hook.
    Chain,
    /// A moan from far down a shaft, which may only be the wind.
    Moan,
    /// Something small running along the foot of a wall.
    Skitter,
    /// A skeleton that has not seen the player, shifting where it stands.
    IdleSkeleton,
    /// A ghoul that has not seen the player, breathing.
    IdleGhoul,
    /// A brute or a lord that has not seen the player, breathing in its
    /// helm.
    IdleBrute,
    /// A portal tearing open where a layer's lord fell: a rip, and the
    /// portal's chord swelling up out of it.
    PortalOpen,
    /// Stepping through a portal: a rush that carries over the fade.
    PortalThrough,
    /// A few coins changing hands over a counter.
    CoinClink,
    /// A fistful of coin poured out on a counter.
    CoinSpill,
    /// Something learned from the trainer: a small solemn bell.
    Train,
    /// The merchant greeting a customer: a pedlar's hum.
    GreetMerchant,
    /// The trainer greeting a pupil: an old soldier's grunt.
    GreetTrainer,
    /// A tower bell far off over the Town's roofs.
    TownBell,
    /// An owl somewhere off in the dark.
    Owl,
    /// A shutter pulled to somewhere in the Town.
    Shutter,
    /// A Barbarian's rage loosed: two heartbeats and the blood rushing up.
    RageLoosed,
    /// Too little rage to loose: one muffled heartbeat, a breath out.
    RageShort,
    /// A Powersurge taking a kill by magic, or Rimed's frost taking hold: a
    /// brief bright shimmer.
    Surge,
    /// Riposte's blow after a parry landing, or a Feint: a thin steel ring,
    /// rising.
    Riposte,
    /// Thorns biting an attacker, or Brittle breaking the footing of the
    /// chilled: a dry, splintering rasp.
    Thorns,
    /// Stamina given back, by Slipstream or Reaver: a breath drawn in.
    Breath,
    /// Mana given back by Siphoning: a soft tone drawn upwards.
    Siphon,
    /// Ambush's blow on the unaware: a deep hollow knock under the hit.
    Ambush,
    /// Flurry at its full count, or Resolve: a ratchet wound tight.
    Flurry,
    /// Plunder's kill paying more: a coin flicked and caught.
    Plunder,
    /// A ghoul gathering itself to pounce: a hiss rising into a shriek.
    BraceGhoul,
    /// The sub-boss gathering itself to charge: a roar, and a heel pawing
    /// the stone.
    BraceBrute,
    /// The boss gathering itself to lunge: a breath drawn in its helm and
    /// the greatsword's steel scraping back.
    BraceLord,
    /// Something setting off on a charge: a rush of air and a drum of feet.
    Rush,
    /// A charge stopped by a wall: a body slammed into stone, and grit
    /// falling.
    Crash,
    /// A spring aside from a shot: claws scrabbling on stone.
    Scrabble,
    /// Whirl: a long round whoosh, loudest as the blow lands and carrying
    /// on round behind.
    Whirl,
    /// War Cry: the player's own bellow, out of the chest.
    WarCry,
    /// Volley: three strings let go at once.
    VolleyRelease,
    /// Piercing Shot drawn: longer and tighter than a plain draw.
    PiercingDraw,
    /// Piercing Shot loosed: a harder, sharper release.
    PiercingRelease,
    /// Nova gathering: air drawn in hard and a cold tone climbing.
    NovaGather,
    /// Nova bursting all round the mage: a bolt's burst, bigger and colder.
    NovaBurst,
    /// Blink: the air snapping shut where the mage was.
    Blink,
    /// A bloat noticing the player: a belch of a moan, bubbling.
    NoticeBloat,
    /// A bloat heaving its fists up to strike: a wet grunt.
    TellBloat,
    /// A slain bloat swelling to burst: a gurgle climbing as its skin
    /// creaks tight.
    SwellBloat,
    /// A bloat bursting: a deep wet clap, and what was in it coming down.
    BurstBloat,
    /// A bloat that has not seen the player: gas shifting in it.
    IdleBloat,
    /// A rat noticing the player: a couple of squeaks.
    NoticeRat,
    /// A rat rearing to bite: a thin chitter.
    TellRat,
    /// A rat slain: a squeal cut short, and a small body dropping.
    DeathRat,
    /// A rat that has not seen the player, snuffling along the floor.
    IdleRat,
    /// A Tomb Guardian noticing the player: a slab grinding round.
    NoticeGuardian,
    /// A Tomb Guardian's maul going up: a short grate of stone.
    TellGuardian,
    /// A Tomb Guardian working up to a slam: the maul scraped in over the
    /// floor.
    HeaveGuardian,
    /// A Tomb Guardian falling to blocks and grit.
    DeathGuardian,
    /// A slam landing, whoever's: the floor booming, and grit falling after.
    Slam,
    /// A Bone Abbot noticing the player: two notes of a hollow chant.
    NoticeAbbot,
    /// A Bone Abbot's bolts gathering: a note climbing an octave.
    GatherAbbot,
    /// A Bone Abbot calling the dead: a cracked bell over a chant.
    TollAbbot,
    /// The called dead coming up: the floor breaking, bones clattering
    /// together.
    BonesRise,
    /// A Bone Abbot dying: the chant sinks, the bones and the crozier fall.
    DeathAbbot,
    /// A Bone Abbot that has not seen the player, muttering its office.
    IdleAbbot,
    /// A Broodmother noticing the player: a deep, ragged screech.
    NoticeBroodmother,
    /// A Broodmother about to spring: a chatter climbing into a screech.
    BraceBroodmother,
    /// A Broodmother calling her young: three shrill cries.
    CallBrood,
    /// A Broodmother dying: a screech run down to a gurgle, and her weight.
    DeathBroodmother,
    /// A Cave Troll noticing the player: a long, vast bellow.
    NoticeTroll,
    /// A Cave Troll about to charge: a roar, and its feet stamped.
    BraceTroll,
    /// A Cave Troll working up to a slam: a breath hauled in, a rising groan.
    HeaveTroll,
    /// A Cave Troll brought down: a groan, and a hill falling.
    DeathTroll,
    /// The Swashbuckler's flintlock fired: the pan, the crack of the charge,
    /// and a boom that rolls on and runs off down the halls.
    Gunshot,
    /// The flintlock loaded again: its cock drawn back, two small clicks.
    FlintlockReady,
    /// Coin found: a single coin, one clean ring.
    FindCoin,
    /// Coin found: a couple of coins.
    FindPair,
    /// Coin found: a few coins, a short jingle.
    FindFew,
    /// Coin found: a handful.
    FindHandful,
    /// Coin found: a purse, a cascade with a ringing finish.
    FindPurse,
    /// Coin found: a trove, a fuller cascade.
    FindTrove,
    /// Coin found: a hoard, the fullest cascade there is, swelling and settling
    /// on a last few bright rings.
    FindHoard,
    /// A wight noticing the player: a dry rasp out of a shut throat.
    NoticeWight,
    /// A wight's sword going up: mail dragged over a shoulder, and a grating
    /// breath.
    TellWight,
    /// A wight slain: a last breath, its mail coming down, its shield after.
    DeathWight,
    /// A wight that has not seen the player: mail settling, a dry breath.
    IdleWight,
    /// A blow turned by a shield: a dull knock on iron-bound wood.
    ShieldKnock,
    /// A shield beaten aside: a crack and a clang.
    ShieldBreak,
    /// A spider noticing the player: a dry, hurried chitter.
    NoticeSpider,
    /// A spider rearing to bite: a hiss with a rasp in it.
    TellSpider,
    /// A spider's feet at a dart in or a spring back: a quick skitter.
    DartSpider,
    /// A spider slain: its shell cracking wet, and its legs curling up.
    DeathSpider,
    /// A spider that has not seen the player: a slow, dry ticking.
    IdleSpider,
    /// An imp noticing the player: a cracked cackle.
    NoticeImp,
    /// An imp's claws going back: a hiss, and a squawk.
    TellImp,
    /// An imp dying: a shriek that cracks and gutters out.
    DeathImp,
    /// An imp that has not seen the player, snickering to itself.
    IdleImp,
    /// Fire gathering in an imp's hand: a short indrawn roar.
    GatherImp,
    /// An imp letting go of its fire: a yip, and the flame going over.
    ThrowImp,
    /// A gob of fire landing: a soft heavy whump, and the floor alight.
    GobLands,
    /// The player burned by the floor under them: a short sizzle.
    Singe,
    /// A gaoler noticing the player: a thick grunt behind iron, his keys
    /// knocked together as he turns.
    NoticeGaoler,
    /// A gaoler heaving his cleaver up: a grunt hauled up from the gut.
    TellGaoler,
    /// A gaoler cut down: a groan running out, his weight, and all his iron
    /// after it.
    DeathGaoler,
    /// A gaoler who has not seen the player: his keys, and a breath through
    /// the mask.
    IdleGaoler,
    /// A gaoler's hook whirled on its chain: iron on air, faster and faster.
    HookWhirl,
    /// The hook let go: a rush of air and the chain running out after it.
    HookThrow,
    /// The hook biting, and the chain snapping taut behind it.
    HookBite,
    /// The hook dropping on stone, missed or beaten off, and its chain.
    HookFall,
    /// Sitting down to a short rest: cloth, a seat on the stone, and one
    /// long breath let out.
    RestShort,
    /// Lying down to a long rest: a pack set down, and breath slowing into
    /// sleep.
    RestLong,
    /// Up from a short rest: a breath drawn in, a small warm tone rising.
    RiseShort,
    /// Up from a long rest: a deep breath, and a warm chord opening upwards.
    RiseLong,
    /// Rested wearing off: a small soft tone sinking.
    FadeShort,
    /// Well Rested wearing off: the same, lower and longer.
    FadeLong,
    /// The arm driven forward in a Palm Strike, and a short hard breath with it.
    PalmStrike,
    /// A Palm Strike going home: a flat, dry crack.
    PalmCrack,
    /// One that a Palm Strike drove back stopped short: a body into stone.
    PalmSlam,
    /// Iron Body beginning: a low breath drawn, and held.
    IronBreath,
    /// Iron Body taking hold: iron settling into its bed.
    IronBody,
    /// Iron Body over: the breath let go.
    IronSpent,
    /// What Iron Body held going out in a blow: a deep knock under it.
    ForceLoosed,
    /// A Master Stroke with steel: a clean whistle of the weapon.
    MasterStroke,
    /// A Master Stroke's arrow: the bow's release, harder.
    MasterArrow,
    /// A Master Stroke's bolt: a spell's release, tighter.
    MasterBolt,
    /// Second Nature beginning: a small bright tone settling on its note.
    SecondNature,
    /// Second Nature over: the same tone let down.
    NatureFades,
    /// A Death Mark gathering: a cold whisper.
    DeathMark,
    /// A Death Mark settling on the one marked: a dull toll.
    MarkSettles,
    /// Unbind gathering: bones shaken in their sockets.
    UnbindGather,
    /// One of the raised bursting: bones flying apart, and a sour breath.
    RaisedBurst,
    /// The dash of a Lunge: cloth and quick feet.
    LungeRush,
    /// The thrust a Lunge ends in.
    LungeThrust,
    /// The blade brought up and held: a scrape and a small ring.
    EnGarde,
    /// The blade let down again with nothing turned: a sleeve.
    GuardLowered,
    /// En Garde's answer: a quick bright thrust.
    Counter,
    /// A Shadowstep: a soft rush inwards and a muffled foot.
    Shadowstep,
    /// A Shadowstep's moment gone by unused: a fold of cloth.
    ShadowLapses,
    /// A Coup de Grace going in: a wet stab, and the blade turned.
    CoupStab,
    /// All the poison in a body going at once: a sour hiss and a gout.
    PoisonSpent,
    /// An Unbind landing: the hold on the raised let go.
    Unbound,
    /// An imp about to blink: a snicker sucked in through its teeth.
    DrawInImp,
    /// An imp gone: the air closing on where it was, a small dull pop.
    GoneImp,
    /// An imp out again somewhere else: a crack of air, and a jeer.
    TauntImp,
    /// A lever's arm thrown down: iron over its ratchet, and the clank as it
    /// comes to its stop.
    LeverPull,
    /// A gate opening somewhere on the floor: its bolts thrown, a great leaf of
    /// iron-bound timber grinding round, and the boom of it coming to rest.
    GateOpen,
    /// A door's bar lifted off its brackets and dropped, and the door swung on
    /// old hinges.
    DoorUnbar,
    /// A door or a gate that will not open, shoved and rattled in its frame.
    DoorHeld,
    /// A trap's plate giving underfoot: a click of stone, and the hollow under
    /// it. All the warning there is.
    PlateSink,
    /// A trap's plate up again and catching: a short rub of stone, a dull tick.
    PlateRise,
    /// A dart loosed from a slit in the wall: a tight snap and a thin whistle.
    DartRelease,
    /// A dart striking home: an arrow's blow, smaller and tighter.
    DartImpact,
    /// A dart spent on stone: a small chip, and it tinkling down.
    DartWall,
    /// A sword's edge going in, over the sound of what it struck.
    BiteBlade,
    /// An axe's head chopping home, over the sound of what it struck.
    BiteAxe,
    /// A mace, a hammer or a staff crushing, over the sound of what it struck.
    BiteBlunt,
    /// A dagger's point going in, over the sound of what it struck.
    BiteKnife,
    /// A bare fist landing, over the sound of what it struck.
    BiteFist,
    /// The blow that kills: a crack and a drop under it, the player's reward.
    KillBlow,
    /// A heavy swing drawn back and held: a grip tightening, up to the moment
    /// it is let go.
    HeavyDraw,
    /// A skeleton crying out at a blow.
    HurtSkeleton,
    /// A ghoul crying out at a blow.
    HurtGhoul,
    /// A brute crying out at a blow.
    HurtBrute,
    /// A lord crying out at a blow.
    HurtLord,
    /// A bloat crying out at a blow.
    HurtBloat,
    /// A rat crying out at a blow.
    HurtRat,
    /// A Tomb Guardian crying out at a blow.
    HurtGuardian,
    /// A Bone Abbot crying out at a blow.
    HurtAbbot,
    /// A Broodmother crying out at a blow.
    HurtBroodmother,
    /// A Cave Troll crying out at a blow.
    HurtTroll,
    /// A wight crying out at a blow.
    HurtWight,
    /// A spider crying out at a blow.
    HurtSpider,
    /// An imp crying out at a blow.
    HurtImp,
    /// A gaoler crying out at a blow.
    HurtGaoler,
    /// A skeleton's foot: dry bone on stone.
    StepBone,
    /// A ghoul's or an imp's foot: a bare sole and claws.
    StepClaw,
    /// An armoured foot: a boot, and iron shifting over it.
    StepBoot,
    /// The foot of something huge: the floor feels it.
    StepGiant,
    /// A rat's or a spider's feet: a quick light patter.
    StepPatter,
    /// Plate armour picked up, put on or put by.
    HandlePlate,
    /// Mail picked up, put on or put by.
    HandleMail,
    /// Leather picked up, put on or put by.
    HandleLeather,
    /// Cloth picked up, put on or put by.
    HandleCloth,
    /// An edged or iron weapon taken in hand or put by.
    HandleBlade,
    /// A bow, a staff or a wooden shield taken in hand or put by.
    HandleWood,
    /// A ring, an amulet or a trinket picked up, put on or put by.
    HandleJewel,
    /// A potion's bottle picked up or put on the belt.
    HandleGlass,
    /// The pack opened: a buckle and leather.
    PackOpen,
    /// The pack shut again.
    PackClose,
    /// The choice moving on a screen: hardly a tick.
    UiMove,
    /// Something chosen on a screen: a small solid knock.
    UiPress,
    /// Something rare falling to the floor.
    DropRare,
    /// Something epic falling to the floor.
    DropEpic,
    /// Something legendary falling to the floor: the best sound there is.
    DropLegendary,
    /// The player's foot on the caves' packed earth and loose stones.
    StepGrit,
    /// The player's foot on the burning deep's cinders.
    StepCinder,
    /// The player's foot on [Town]'s cobbles, in the open air.
    StepCobble,
    /// Plate shifting on the player as they walk.
    WornPlate,
    /// Mail shifting on the player as they walk.
    WornMail,
    /// Leather creaking on the player as they walk.
    WornLeather,
    /// The player's own heart, when there is little life left.
    Heartbeat,
    /// A lord drawing back to strike.
    TellLord,
    /// A lord at rest, breathing in its helm.
    IdleLord,
    /// A Bone Abbot drawing back its crozier.
    TellAbbot,
    /// A Broodmother rearing back to bite.
    TellBroodmother,
    /// A Broodmother with nothing to chase.
    IdleBroodmother,
    /// A Cave Troll raising a fist.
    TellTroll,
    /// A Cave Troll asleep on its feet.
    IdleTroll,
    /// A frost flask breaking, and the cold let out of it.
    FrostBurst,
    /// A black candle lit: a match, and a low breath.
    CandleLit,
    /// A floor chart unrolled.
    ChartOpened,
    /// Oil wiped along a weapon.
    OilWiped,
    /// A mimic's lid flung open on whoever came too near.
    NoticeMimic,
    /// A mimic drawing its lid back to bite.
    TellMimic,
    /// A mimic coming apart, wood and all.
    DeathMimic,
    /// A shut chest that breathes, hardly to be heard.
    IdleMimic,
    /// A mimic crying out at a blow.
    HurtMimic,
    /// A mourner's sobbing caught short as she looks up.
    NoticeMourner,
    /// A mourner drawing her arm back.
    TellMourner,
    /// A mourner's last breath let go.
    DeathMourner,
    /// A mourner weeping to herself.
    IdleMourner,
    /// A mourner crying out at a blow.
    HurtMourner,
    /// A mourner's keening, climbing for as long as it takes her.
    KeenMourner,
    /// The keening let go, over all who hear it.
    KeenLoosed,
    /// A grub's head coming up.
    NoticeGrub,
    /// A grub rearing to bite.
    TellGrub,
    /// A grub's length going slack.
    DeathGrub,
    /// A grub working its jaws.
    IdleGrub,
    /// A grub crying out at a blow.
    HurtGrub,
    /// A grub going down through the floor.
    DiveGrub,
    /// The floor working where a grub is about to come up.
    RumbleGrub,
    /// A grub breaking up out of the floor.
    EruptGrub,
    /// A slag golem's grate swinging open on its fire.
    NoticeGolem,
    /// A slag golem hauling an arm back.
    TellGolem,
    /// A slag golem's fire going out and its iron coming down.
    DeathGolem,
    /// A slag golem's bellows.
    IdleGolem,
    /// A slag golem ringing at a blow.
    HurtGolem,
    /// A slag golem heaving both arms up to bring them down.
    HeaveGolem,
    /// A slag golem raking slag out of its own belly.
    StokeGolem,
    /// A cinder drake's roar.
    NoticeDrake,
    /// A cinder drake drawing its neck back to snap.
    TellDrake,
    /// A cinder drake's fall.
    DeathDrake,
    /// A cinder drake breathing where it lies.
    IdleDrake,
    /// A cinder drake crying out at a blow.
    HurtDrake,
    /// A cinder drake's wings cracking open before it swoops.
    BraceDrake,
    /// A cinder drake drawing breath, the fire climbing in its throat.
    InhaleDrake,
    /// A cinder drake's fire, for as long as the breath lasts.
    BreathDrake,
    /// A cinder drake calling imps up out of the fire.
    CallDrake,
    /// A hand laid on an altar, and the stone answering.
    AltarTouched,
    /// A bargain struck at one.
    BargainStruck,
    /// A Second Grave Ring getting the player up from a killing blow.
    GraveRefused,
    /// A spike trap's iron shooting up through its plate.
    SpikesUp,
    /// A flame trap's gas caught, and the roar of it.
    JetLit,
    /// A gas trap's vent letting go.
    GasVented,
    /// Its cloud going up.
    GasLit,
    /// A torch put out.
    TorchSnuffed,
}

impl SoundId {
    pub const ALL: [SoundId; 295] = [
        SoundId::SwingLight,
        SoundId::SwingHeavy,
        SoundId::Miss,
        SoundId::HitBone,
        SoundId::HitFlesh,
        SoundId::HitArmour,
        SoundId::Thump,
        SoundId::BowDraw,
        SoundId::BowRelease,
        SoundId::ArrowImpact,
        SoundId::ArrowWall,
        SoundId::Cast,
        SoundId::BoltRelease,
        SoundId::BoltBurst,
        SoundId::Fizzle,
        SoundId::NoticeSkeleton,
        SoundId::NoticeGhoul,
        SoundId::NoticeBrute,
        SoundId::NoticeLord,
        SoundId::TellSkeleton,
        SoundId::TellGhoul,
        SoundId::TellHeavy,
        SoundId::DeathSkeleton,
        SoundId::DeathGhoul,
        SoundId::DeathBrute,
        SoundId::DeathLord,
        SoundId::PlayerHurt,
        SoundId::PlayerDeath,
        SoundId::Drink,
        SoundId::ChestOpen,
        SoundId::PickUp,
        SoundId::Footstep,
        SoundId::Stairs,
        SoundId::SecretDoor,
        SoundId::Deny,
        SoundId::Block,
        SoundId::Parry,
        SoundId::GuardBreak,
        SoundId::LevelUp,
        SoundId::WoodSmash,
        SoundId::ClaySmash,
        SoundId::WoodKnock,
        SoundId::Drip,
        SoundId::Settle,
        SoundId::Chain,
        SoundId::Moan,
        SoundId::Skitter,
        SoundId::IdleSkeleton,
        SoundId::IdleGhoul,
        SoundId::IdleBrute,
        SoundId::PortalOpen,
        SoundId::PortalThrough,
        SoundId::CoinClink,
        SoundId::CoinSpill,
        SoundId::Train,
        SoundId::GreetMerchant,
        SoundId::GreetTrainer,
        SoundId::TownBell,
        SoundId::Owl,
        SoundId::Shutter,
        SoundId::RageLoosed,
        SoundId::RageShort,
        SoundId::Surge,
        SoundId::Riposte,
        SoundId::Thorns,
        SoundId::Breath,
        SoundId::Siphon,
        SoundId::Ambush,
        SoundId::Flurry,
        SoundId::Plunder,
        SoundId::BraceGhoul,
        SoundId::BraceBrute,
        SoundId::BraceLord,
        SoundId::Rush,
        SoundId::Crash,
        SoundId::Scrabble,
        SoundId::Whirl,
        SoundId::WarCry,
        SoundId::VolleyRelease,
        SoundId::PiercingDraw,
        SoundId::PiercingRelease,
        SoundId::NovaGather,
        SoundId::NovaBurst,
        SoundId::Blink,
        SoundId::NoticeBloat,
        SoundId::TellBloat,
        SoundId::SwellBloat,
        SoundId::BurstBloat,
        SoundId::IdleBloat,
        SoundId::NoticeRat,
        SoundId::TellRat,
        SoundId::DeathRat,
        SoundId::IdleRat,
        SoundId::NoticeGuardian,
        SoundId::TellGuardian,
        SoundId::HeaveGuardian,
        SoundId::DeathGuardian,
        SoundId::Slam,
        SoundId::NoticeAbbot,
        SoundId::GatherAbbot,
        SoundId::TollAbbot,
        SoundId::BonesRise,
        SoundId::DeathAbbot,
        SoundId::IdleAbbot,
        SoundId::NoticeBroodmother,
        SoundId::BraceBroodmother,
        SoundId::CallBrood,
        SoundId::DeathBroodmother,
        SoundId::NoticeTroll,
        SoundId::BraceTroll,
        SoundId::HeaveTroll,
        SoundId::DeathTroll,
        SoundId::Gunshot,
        SoundId::FlintlockReady,
        SoundId::FindCoin,
        SoundId::FindPair,
        SoundId::FindFew,
        SoundId::FindHandful,
        SoundId::FindPurse,
        SoundId::FindTrove,
        SoundId::FindHoard,
        SoundId::NoticeWight,
        SoundId::TellWight,
        SoundId::DeathWight,
        SoundId::IdleWight,
        SoundId::ShieldKnock,
        SoundId::ShieldBreak,
        SoundId::NoticeSpider,
        SoundId::TellSpider,
        SoundId::DartSpider,
        SoundId::DeathSpider,
        SoundId::IdleSpider,
        SoundId::NoticeImp,
        SoundId::TellImp,
        SoundId::DeathImp,
        SoundId::IdleImp,
        SoundId::GatherImp,
        SoundId::ThrowImp,
        SoundId::GobLands,
        SoundId::Singe,
        SoundId::NoticeGaoler,
        SoundId::TellGaoler,
        SoundId::DeathGaoler,
        SoundId::IdleGaoler,
        SoundId::HookWhirl,
        SoundId::HookThrow,
        SoundId::HookBite,
        SoundId::HookFall,
        SoundId::RestShort,
        SoundId::RestLong,
        SoundId::RiseShort,
        SoundId::RiseLong,
        SoundId::FadeShort,
        SoundId::FadeLong,
        SoundId::PalmStrike,
        SoundId::PalmCrack,
        SoundId::PalmSlam,
        SoundId::IronBreath,
        SoundId::IronBody,
        SoundId::IronSpent,
        SoundId::ForceLoosed,
        SoundId::MasterStroke,
        SoundId::MasterArrow,
        SoundId::MasterBolt,
        SoundId::SecondNature,
        SoundId::NatureFades,
        SoundId::DeathMark,
        SoundId::MarkSettles,
        SoundId::UnbindGather,
        SoundId::RaisedBurst,
        SoundId::LungeRush,
        SoundId::LungeThrust,
        SoundId::EnGarde,
        SoundId::GuardLowered,
        SoundId::Counter,
        SoundId::Shadowstep,
        SoundId::ShadowLapses,
        SoundId::CoupStab,
        SoundId::PoisonSpent,
        SoundId::Unbound,
        SoundId::DrawInImp,
        SoundId::GoneImp,
        SoundId::TauntImp,
        SoundId::LeverPull,
        SoundId::GateOpen,
        SoundId::DoorUnbar,
        SoundId::DoorHeld,
        SoundId::PlateSink,
        SoundId::PlateRise,
        SoundId::DartRelease,
        SoundId::DartImpact,
        SoundId::DartWall,
        SoundId::BiteBlade,
        SoundId::BiteAxe,
        SoundId::BiteBlunt,
        SoundId::BiteKnife,
        SoundId::BiteFist,
        SoundId::KillBlow,
        SoundId::HeavyDraw,
        SoundId::HurtSkeleton,
        SoundId::HurtGhoul,
        SoundId::HurtBrute,
        SoundId::HurtLord,
        SoundId::HurtBloat,
        SoundId::HurtRat,
        SoundId::HurtGuardian,
        SoundId::HurtAbbot,
        SoundId::HurtBroodmother,
        SoundId::HurtTroll,
        SoundId::HurtWight,
        SoundId::HurtSpider,
        SoundId::HurtImp,
        SoundId::HurtGaoler,
        SoundId::StepBone,
        SoundId::StepClaw,
        SoundId::StepBoot,
        SoundId::StepGiant,
        SoundId::StepPatter,
        SoundId::HandlePlate,
        SoundId::HandleMail,
        SoundId::HandleLeather,
        SoundId::HandleCloth,
        SoundId::HandleBlade,
        SoundId::HandleWood,
        SoundId::HandleJewel,
        SoundId::HandleGlass,
        SoundId::PackOpen,
        SoundId::PackClose,
        SoundId::UiMove,
        SoundId::UiPress,
        SoundId::DropRare,
        SoundId::DropEpic,
        SoundId::DropLegendary,
        SoundId::StepGrit,
        SoundId::StepCinder,
        SoundId::StepCobble,
        SoundId::WornPlate,
        SoundId::WornMail,
        SoundId::WornLeather,
        SoundId::Heartbeat,
        SoundId::TellLord,
        SoundId::IdleLord,
        SoundId::TellAbbot,
        SoundId::TellBroodmother,
        SoundId::IdleBroodmother,
        SoundId::TellTroll,
        SoundId::IdleTroll,
        SoundId::FrostBurst,
        SoundId::CandleLit,
        SoundId::ChartOpened,
        SoundId::OilWiped,
        SoundId::NoticeMimic,
        SoundId::TellMimic,
        SoundId::DeathMimic,
        SoundId::IdleMimic,
        SoundId::HurtMimic,
        SoundId::NoticeMourner,
        SoundId::TellMourner,
        SoundId::DeathMourner,
        SoundId::IdleMourner,
        SoundId::HurtMourner,
        SoundId::KeenMourner,
        SoundId::KeenLoosed,
        SoundId::NoticeGrub,
        SoundId::TellGrub,
        SoundId::DeathGrub,
        SoundId::IdleGrub,
        SoundId::HurtGrub,
        SoundId::DiveGrub,
        SoundId::RumbleGrub,
        SoundId::EruptGrub,
        SoundId::NoticeGolem,
        SoundId::TellGolem,
        SoundId::DeathGolem,
        SoundId::IdleGolem,
        SoundId::HurtGolem,
        SoundId::HeaveGolem,
        SoundId::StokeGolem,
        SoundId::NoticeDrake,
        SoundId::TellDrake,
        SoundId::DeathDrake,
        SoundId::IdleDrake,
        SoundId::HurtDrake,
        SoundId::BraceDrake,
        SoundId::InhaleDrake,
        SoundId::BreathDrake,
        SoundId::CallDrake,
        SoundId::AltarTouched,
        SoundId::BargainStruck,
        SoundId::GraveRefused,
        SoundId::SpikesUp,
        SoundId::JetLit,
        SoundId::GasVented,
        SoundId::GasLit,
        SoundId::TorchSnuffed,
    ];

    /// Its position in [`SoundId::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }

    /// A file-friendly name.
    pub fn name(self) -> &'static str {
        match self {
            SoundId::SwingLight => "swing_light",
            SoundId::SwingHeavy => "swing_heavy",
            SoundId::Miss => "miss",
            SoundId::HitBone => "hit_bone",
            SoundId::HitFlesh => "hit_flesh",
            SoundId::HitArmour => "hit_armour",
            SoundId::Thump => "thump",
            SoundId::BowDraw => "bow_draw",
            SoundId::BowRelease => "bow_release",
            SoundId::ArrowImpact => "arrow_impact",
            SoundId::ArrowWall => "arrow_wall",
            SoundId::Cast => "cast",
            SoundId::BoltRelease => "bolt_release",
            SoundId::BoltBurst => "bolt_burst",
            SoundId::Fizzle => "fizzle",
            SoundId::NoticeSkeleton => "notice_skeleton",
            SoundId::NoticeGhoul => "notice_ghoul",
            SoundId::NoticeBrute => "notice_brute",
            SoundId::NoticeLord => "notice_lord",
            SoundId::TellSkeleton => "tell_skeleton",
            SoundId::TellGhoul => "tell_ghoul",
            SoundId::TellHeavy => "tell_heavy",
            SoundId::DeathSkeleton => "death_skeleton",
            SoundId::DeathGhoul => "death_ghoul",
            SoundId::DeathBrute => "death_brute",
            SoundId::DeathLord => "death_lord",
            SoundId::PlayerHurt => "player_hurt",
            SoundId::PlayerDeath => "player_death",
            SoundId::Drink => "drink",
            SoundId::ChestOpen => "chest_open",
            SoundId::PickUp => "pick_up",
            SoundId::Footstep => "footstep",
            SoundId::Stairs => "stairs",
            SoundId::SecretDoor => "secret_door",
            SoundId::Deny => "deny",
            SoundId::Block => "block",
            SoundId::Parry => "parry",
            SoundId::GuardBreak => "guard_break",
            SoundId::LevelUp => "level_up",
            SoundId::WoodSmash => "wood_smash",
            SoundId::ClaySmash => "clay_smash",
            SoundId::WoodKnock => "wood_knock",
            SoundId::Drip => "drip",
            SoundId::Settle => "settle",
            SoundId::Chain => "chain",
            SoundId::Moan => "moan",
            SoundId::Skitter => "skitter",
            SoundId::IdleSkeleton => "idle_skeleton",
            SoundId::IdleGhoul => "idle_ghoul",
            SoundId::IdleBrute => "idle_brute",
            SoundId::PortalOpen => "portal_open",
            SoundId::PortalThrough => "portal_through",
            SoundId::CoinClink => "coin_clink",
            SoundId::CoinSpill => "coin_spill",
            SoundId::Train => "train",
            SoundId::GreetMerchant => "greet_merchant",
            SoundId::GreetTrainer => "greet_trainer",
            SoundId::TownBell => "town_bell",
            SoundId::Owl => "owl",
            SoundId::Shutter => "shutter",
            SoundId::RageLoosed => "rage_loosed",
            SoundId::RageShort => "rage_short",
            SoundId::Surge => "surge",
            SoundId::Gunshot => "gunshot",
            SoundId::FlintlockReady => "flintlock_ready",
            SoundId::Riposte => "riposte",
            SoundId::Thorns => "thorns",
            SoundId::Breath => "breath",
            SoundId::Siphon => "siphon",
            SoundId::Ambush => "ambush",
            SoundId::Flurry => "flurry",
            SoundId::Plunder => "plunder",
            SoundId::BraceGhoul => "brace_ghoul",
            SoundId::BraceBrute => "brace_brute",
            SoundId::BraceLord => "brace_lord",
            SoundId::Rush => "rush",
            SoundId::Crash => "crash",
            SoundId::Scrabble => "scrabble",
            SoundId::Whirl => "whirl",
            SoundId::WarCry => "war_cry",
            SoundId::VolleyRelease => "volley_release",
            SoundId::PiercingDraw => "piercing_draw",
            SoundId::PiercingRelease => "piercing_release",
            SoundId::NovaGather => "nova_gather",
            SoundId::NovaBurst => "nova_burst",
            SoundId::Blink => "blink",
            SoundId::NoticeBloat => "notice_bloat",
            SoundId::TellBloat => "tell_bloat",
            SoundId::SwellBloat => "swell_bloat",
            SoundId::BurstBloat => "burst_bloat",
            SoundId::IdleBloat => "idle_bloat",
            SoundId::NoticeRat => "notice_rat",
            SoundId::TellRat => "tell_rat",
            SoundId::DeathRat => "death_rat",
            SoundId::IdleRat => "idle_rat",
            SoundId::NoticeGuardian => "notice_guardian",
            SoundId::TellGuardian => "tell_guardian",
            SoundId::HeaveGuardian => "heave_guardian",
            SoundId::DeathGuardian => "death_guardian",
            SoundId::Slam => "slam",
            SoundId::NoticeAbbot => "notice_abbot",
            SoundId::GatherAbbot => "gather_abbot",
            SoundId::TollAbbot => "toll_abbot",
            SoundId::BonesRise => "bones_rise",
            SoundId::DeathAbbot => "death_abbot",
            SoundId::IdleAbbot => "idle_abbot",
            SoundId::NoticeBroodmother => "notice_broodmother",
            SoundId::BraceBroodmother => "brace_broodmother",
            SoundId::CallBrood => "call_brood",
            SoundId::DeathBroodmother => "death_broodmother",
            SoundId::NoticeTroll => "notice_troll",
            SoundId::BraceTroll => "brace_troll",
            SoundId::HeaveTroll => "heave_troll",
            SoundId::DeathTroll => "death_troll",
            SoundId::FindCoin => "find_coin",
            SoundId::FindPair => "find_pair",
            SoundId::FindFew => "find_few",
            SoundId::FindHandful => "find_handful",
            SoundId::FindPurse => "find_purse",
            SoundId::FindTrove => "find_trove",
            SoundId::FindHoard => "find_hoard",
            SoundId::NoticeWight => "notice_wight",
            SoundId::TellWight => "tell_wight",
            SoundId::DeathWight => "death_wight",
            SoundId::IdleWight => "idle_wight",
            SoundId::ShieldKnock => "shield_knock",
            SoundId::ShieldBreak => "shield_break",
            SoundId::NoticeSpider => "notice_spider",
            SoundId::TellSpider => "tell_spider",
            SoundId::DartSpider => "dart_spider",
            SoundId::DeathSpider => "death_spider",
            SoundId::IdleSpider => "idle_spider",
            SoundId::NoticeImp => "notice_imp",
            SoundId::TellImp => "tell_imp",
            SoundId::DeathImp => "death_imp",
            SoundId::IdleImp => "idle_imp",
            SoundId::GatherImp => "gather_imp",
            SoundId::ThrowImp => "throw_imp",
            SoundId::GobLands => "gob_lands",
            SoundId::Singe => "singe",
            SoundId::NoticeGaoler => "notice_gaoler",
            SoundId::TellGaoler => "tell_gaoler",
            SoundId::DeathGaoler => "death_gaoler",
            SoundId::IdleGaoler => "idle_gaoler",
            SoundId::HookWhirl => "hook_whirl",
            SoundId::HookThrow => "hook_throw",
            SoundId::HookBite => "hook_bite",
            SoundId::HookFall => "hook_fall",
            SoundId::RestShort => "rest_short",
            SoundId::RestLong => "rest_long",
            SoundId::RiseShort => "rise_short",
            SoundId::RiseLong => "rise_long",
            SoundId::FadeShort => "fade_short",
            SoundId::FadeLong => "fade_long",
            SoundId::PalmStrike => "palm_strike",
            SoundId::PalmCrack => "palm_crack",
            SoundId::PalmSlam => "palm_slam",
            SoundId::IronBreath => "iron_breath",
            SoundId::IronBody => "iron_body",
            SoundId::IronSpent => "iron_spent",
            SoundId::ForceLoosed => "force_loosed",
            SoundId::MasterStroke => "master_stroke",
            SoundId::MasterArrow => "master_arrow",
            SoundId::MasterBolt => "master_bolt",
            SoundId::SecondNature => "second_nature",
            SoundId::NatureFades => "nature_fades",
            SoundId::DeathMark => "death_mark",
            SoundId::MarkSettles => "mark_settles",
            SoundId::UnbindGather => "unbind_gather",
            SoundId::RaisedBurst => "raised_burst",
            SoundId::LungeRush => "lunge_rush",
            SoundId::LungeThrust => "lunge_thrust",
            SoundId::EnGarde => "en_garde",
            SoundId::GuardLowered => "guard_lowered",
            SoundId::Counter => "counter",
            SoundId::Shadowstep => "shadowstep",
            SoundId::ShadowLapses => "shadow_lapses",
            SoundId::CoupStab => "coup_stab",
            SoundId::PoisonSpent => "poison_spent",
            SoundId::Unbound => "unbound",
            SoundId::DrawInImp => "draw_in_imp",
            SoundId::GoneImp => "gone_imp",
            SoundId::TauntImp => "taunt_imp",
            SoundId::LeverPull => "lever_pull",
            SoundId::GateOpen => "gate_open",
            SoundId::DoorUnbar => "door_unbar",
            SoundId::DoorHeld => "door_held",
            SoundId::PlateSink => "plate_sink",
            SoundId::PlateRise => "plate_rise",
            SoundId::DartRelease => "dart_release",
            SoundId::DartImpact => "dart_impact",
            SoundId::DartWall => "dart_wall",
            SoundId::BiteBlade => "bite_blade",
            SoundId::BiteAxe => "bite_axe",
            SoundId::BiteBlunt => "bite_blunt",
            SoundId::BiteKnife => "bite_knife",
            SoundId::BiteFist => "bite_fist",
            SoundId::KillBlow => "kill_blow",
            SoundId::HeavyDraw => "heavy_draw",
            SoundId::HurtSkeleton => "hurt_skeleton",
            SoundId::HurtGhoul => "hurt_ghoul",
            SoundId::HurtBrute => "hurt_brute",
            SoundId::HurtLord => "hurt_lord",
            SoundId::HurtBloat => "hurt_bloat",
            SoundId::HurtRat => "hurt_rat",
            SoundId::HurtGuardian => "hurt_guardian",
            SoundId::HurtAbbot => "hurt_abbot",
            SoundId::HurtBroodmother => "hurt_broodmother",
            SoundId::HurtTroll => "hurt_troll",
            SoundId::HurtWight => "hurt_wight",
            SoundId::HurtSpider => "hurt_spider",
            SoundId::HurtImp => "hurt_imp",
            SoundId::HurtGaoler => "hurt_gaoler",
            SoundId::StepBone => "step_bone",
            SoundId::StepClaw => "step_claw",
            SoundId::StepBoot => "step_boot",
            SoundId::StepGiant => "step_giant",
            SoundId::StepPatter => "step_patter",
            SoundId::HandlePlate => "handle_plate",
            SoundId::HandleMail => "handle_mail",
            SoundId::HandleLeather => "handle_leather",
            SoundId::HandleCloth => "handle_cloth",
            SoundId::HandleBlade => "handle_blade",
            SoundId::HandleWood => "handle_wood",
            SoundId::HandleJewel => "handle_jewel",
            SoundId::HandleGlass => "handle_glass",
            SoundId::PackOpen => "pack_open",
            SoundId::PackClose => "pack_close",
            SoundId::UiMove => "ui_move",
            SoundId::UiPress => "ui_press",
            SoundId::DropRare => "drop_rare",
            SoundId::DropEpic => "drop_epic",
            SoundId::DropLegendary => "drop_legendary",
            SoundId::StepGrit => "step_grit",
            SoundId::StepCinder => "step_cinder",
            SoundId::StepCobble => "step_cobble",
            SoundId::WornPlate => "worn_plate",
            SoundId::WornMail => "worn_mail",
            SoundId::WornLeather => "worn_leather",
            SoundId::Heartbeat => "heartbeat",
            SoundId::TellLord => "tell_lord",
            SoundId::IdleLord => "idle_lord",
            SoundId::TellAbbot => "tell_abbot",
            SoundId::TellBroodmother => "tell_broodmother",
            SoundId::IdleBroodmother => "idle_broodmother",
            SoundId::TellTroll => "tell_troll",
            SoundId::IdleTroll => "idle_troll",
            SoundId::FrostBurst => "frost_burst",
            SoundId::CandleLit => "candle_lit",
            SoundId::ChartOpened => "chart_opened",
            SoundId::OilWiped => "oil_wiped",
            SoundId::NoticeMimic => "notice_mimic",
            SoundId::TellMimic => "tell_mimic",
            SoundId::DeathMimic => "death_mimic",
            SoundId::IdleMimic => "idle_mimic",
            SoundId::HurtMimic => "hurt_mimic",
            SoundId::NoticeMourner => "notice_mourner",
            SoundId::TellMourner => "tell_mourner",
            SoundId::DeathMourner => "death_mourner",
            SoundId::IdleMourner => "idle_mourner",
            SoundId::HurtMourner => "hurt_mourner",
            SoundId::KeenMourner => "keen_mourner",
            SoundId::KeenLoosed => "keen_loosed",
            SoundId::NoticeGrub => "notice_grub",
            SoundId::TellGrub => "tell_grub",
            SoundId::DeathGrub => "death_grub",
            SoundId::IdleGrub => "idle_grub",
            SoundId::HurtGrub => "hurt_grub",
            SoundId::DiveGrub => "dive_grub",
            SoundId::RumbleGrub => "rumble_grub",
            SoundId::EruptGrub => "erupt_grub",
            SoundId::NoticeGolem => "notice_golem",
            SoundId::TellGolem => "tell_golem",
            SoundId::DeathGolem => "death_golem",
            SoundId::IdleGolem => "idle_golem",
            SoundId::HurtGolem => "hurt_golem",
            SoundId::HeaveGolem => "heave_golem",
            SoundId::StokeGolem => "stoke_golem",
            SoundId::NoticeDrake => "notice_drake",
            SoundId::TellDrake => "tell_drake",
            SoundId::DeathDrake => "death_drake",
            SoundId::IdleDrake => "idle_drake",
            SoundId::HurtDrake => "hurt_drake",
            SoundId::BraceDrake => "brace_drake",
            SoundId::InhaleDrake => "inhale_drake",
            SoundId::BreathDrake => "breath_drake",
            SoundId::CallDrake => "call_drake",
            SoundId::AltarTouched => "altar_touched",
            SoundId::BargainStruck => "bargain_struck",
            SoundId::GraveRefused => "grave_refused",
            SoundId::SpikesUp => "spikes_up",
            SoundId::JetLit => "jet_lit",
            SoundId::GasVented => "gas_vented",
            SoundId::GasLit => "gas_lit",
            SoundId::TorchSnuffed => "torch_snuffed",
        }
    }

    /// How many variants are rendered.
    pub fn variants(self) -> usize {
        match self {
            // Heard over and over (a smash for five kinds of prop): more to
            // go round.
            SoundId::WoodSmash | SoundId::Drip | SoundId::CoinClink => 6,
            // The same: most kills that pay anything pay these.
            SoundId::FindCoin | SoundId::FindPair | SoundId::FindFew => 6,
            SoundId::NoticeLord | SoundId::DeathLord | SoundId::PlayerDeath => 4,
            // The same: long, and heard once in a layer.
            SoundId::NoticeAbbot | SoundId::NoticeTroll | SoundId::NoticeDrake => 4,
            SoundId::DeathGuardian
            | SoundId::DeathAbbot
            | SoundId::DeathBroodmother
            | SoundId::DeathTroll
            | SoundId::DeathDrake => 4,
            SoundId::DropLegendary => 3,
            SoundId::PackOpen
            | SoundId::PackClose
            | SoundId::DropRare
            | SoundId::DropEpic
            | SoundId::Heartbeat => 4,
            SoundId::BiteBlade
            | SoundId::BiteAxe
            | SoundId::BiteBlunt
            | SoundId::BiteKnife
            | SoundId::BiteFist
            | SoundId::KillBlow
            | SoundId::StepBone
            | SoundId::StepClaw
            | SoundId::StepBoot
            | SoundId::StepGiant
            | SoundId::StepPatter
            | SoundId::WornPlate
            | SoundId::WornMail
            | SoundId::WornLeather => 6,
            SoundId::Footstep | SoundId::StepGrit | SoundId::StepCinder | SoundId::StepCobble => 8,
            _ => 5,
        }
    }

    /// The peak each variant is scaled to. The same for every sound: how
    /// loud each plays is set when it is played, by measuring its loudness
    /// (see `trim_for` and `tier` in the sound module), not here.
    fn level(self) -> f32 {
        0.9
    }

    /// The seed of one variant.
    fn seed(self, variant: usize) -> u64 {
        (self.index() as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (variant as u64 + 1)
    }

    /// Renders variant `variant`, finished and ready to play at
    /// [`super::dsp::RATE`].
    pub fn render(self, variant: usize) -> Vec<f32> {
        let d = &mut Dice::new(self.seed(variant));
        let raw = match self {
            SoundId::SwingLight => swing_light(d),
            SoundId::SwingHeavy => swing_heavy(d),
            SoundId::Miss => miss(d),
            SoundId::HitBone => hit_bone(d),
            SoundId::HitFlesh => hit_flesh(d),
            SoundId::HitArmour => hit_armour(d),
            SoundId::Thump => thump(d),
            SoundId::BowDraw => bow_draw(d),
            SoundId::BowRelease => bow_release(d),
            SoundId::ArrowImpact => arrow_impact(d),
            SoundId::ArrowWall => arrow_wall(d),
            SoundId::Cast => cast(d),
            SoundId::BoltRelease => bolt_release(d),
            SoundId::BoltBurst => bolt_burst(d),
            SoundId::Fizzle => fizzle(d),
            SoundId::NoticeSkeleton => notice_skeleton(d),
            SoundId::NoticeGhoul => notice_ghoul(d),
            SoundId::NoticeBrute => notice_brute(d),
            SoundId::NoticeLord => notice_lord(d),
            SoundId::TellSkeleton => tell_skeleton(d),
            SoundId::TellGhoul => tell_ghoul(d),
            SoundId::TellHeavy => tell_heavy(d),
            SoundId::DeathSkeleton => death_skeleton(d),
            SoundId::DeathGhoul => death_ghoul(d),
            SoundId::DeathBrute => death_brute(d),
            SoundId::DeathLord => death_lord(d),
            SoundId::PlayerHurt => player_hurt(d),
            SoundId::PlayerDeath => player_death(d),
            SoundId::Drink => drink(d),
            SoundId::ChestOpen => chest_open(d),
            SoundId::PickUp => pick_up(d),
            SoundId::Footstep => ground::step_stone(d),
            SoundId::Stairs => stairs(d),
            SoundId::SecretDoor => secret_door(d),
            SoundId::Deny => deny(d),
            SoundId::Block => block(d),
            SoundId::Parry => parry(d),
            SoundId::GuardBreak => guard_break(d),
            SoundId::LevelUp => level_up(d),
            SoundId::WoodSmash => wood_smash(d),
            SoundId::ClaySmash => clay_smash(d),
            SoundId::WoodKnock => wood_knock(d),
            SoundId::Drip => drip(d),
            SoundId::Settle => settle(d),
            SoundId::Chain => chain(d),
            SoundId::Moan => moan(d),
            SoundId::Skitter => skitter(d),
            SoundId::IdleSkeleton => idle_skeleton(d),
            SoundId::IdleGhoul => idle_ghoul(d),
            SoundId::IdleBrute => idle_brute(d),
            SoundId::PortalOpen => portal_open(d),
            SoundId::PortalThrough => portal_through(d),
            SoundId::CoinClink => coin_clink(d),
            SoundId::CoinSpill => coin_spill(d),
            SoundId::Train => train(d),
            SoundId::GreetMerchant => greet_merchant(d),
            SoundId::GreetTrainer => greet_trainer(d),
            SoundId::TownBell => town_bell(d),
            SoundId::Owl => owl(d),
            SoundId::Shutter => shutter(d),
            SoundId::RageLoosed => rage_loosed(d),
            SoundId::RageShort => rage_short(d),
            SoundId::Surge => surge(d),
            SoundId::Gunshot => gunshot(d),
            SoundId::FlintlockReady => flintlock_ready(d),
            SoundId::Riposte => riposte(d),
            SoundId::Thorns => thorns(d),
            SoundId::Breath => breath_in(d),
            SoundId::Siphon => siphon(d),
            SoundId::Ambush => ambush(d),
            SoundId::Flurry => flurry(d),
            SoundId::Plunder => plunder(d),
            SoundId::BraceGhoul => brace_ghoul(d),
            SoundId::BraceBrute => brace_brute(d),
            SoundId::BraceLord => brace_lord(d),
            SoundId::Rush => rush(d),
            SoundId::Crash => crash(d),
            SoundId::Scrabble => scrabble(d),
            SoundId::Whirl => whirl(d),
            SoundId::WarCry => war_cry(d),
            SoundId::VolleyRelease => volley_release(d),
            SoundId::PiercingDraw => piercing_draw(d),
            SoundId::PiercingRelease => piercing_release(d),
            SoundId::NovaGather => nova_gather(d),
            SoundId::NovaBurst => nova_burst(d),
            SoundId::Blink => blink(d),
            SoundId::NoticeBloat => notice_bloat(d),
            SoundId::TellBloat => tell_bloat(d),
            SoundId::SwellBloat => swell_bloat(d),
            SoundId::BurstBloat => burst_bloat(d),
            SoundId::IdleBloat => idle_bloat(d),
            SoundId::NoticeRat => notice_rat(d),
            SoundId::TellRat => tell_rat(d),
            SoundId::DeathRat => death_rat(d),
            SoundId::IdleRat => idle_rat(d),
            SoundId::NoticeGuardian => notice_guardian(d),
            SoundId::TellGuardian => tell_guardian(d),
            SoundId::HeaveGuardian => heave_guardian(d),
            SoundId::DeathGuardian => death_guardian(d),
            SoundId::Slam => slam(d),
            SoundId::NoticeAbbot => notice_abbot(d),
            SoundId::GatherAbbot => gather_abbot(d),
            SoundId::TollAbbot => toll_abbot(d),
            SoundId::BonesRise => bones_rise(d),
            SoundId::DeathAbbot => death_abbot(d),
            SoundId::IdleAbbot => idle_abbot(d),
            SoundId::NoticeBroodmother => notice_broodmother(d),
            SoundId::BraceBroodmother => brace_broodmother(d),
            SoundId::CallBrood => call_brood(d),
            SoundId::DeathBroodmother => death_broodmother(d),
            SoundId::NoticeTroll => notice_troll(d),
            SoundId::BraceTroll => brace_troll(d),
            SoundId::HeaveTroll => heave_troll(d),
            SoundId::DeathTroll => death_troll(d),
            SoundId::FindCoin => finds::found(d, &finds::COIN),
            SoundId::FindPair => finds::found(d, &finds::PAIR),
            SoundId::FindFew => finds::found(d, &finds::FEW),
            SoundId::FindHandful => finds::found(d, &finds::HANDFUL),
            SoundId::FindPurse => finds::found(d, &finds::PURSE),
            SoundId::FindTrove => finds::found(d, &finds::TROVE),
            SoundId::FindHoard => finds::found(d, &finds::HOARD),
            SoundId::NoticeWight => notice_wight(d),
            SoundId::TellWight => tell_wight(d),
            SoundId::DeathWight => death_wight(d),
            SoundId::IdleWight => idle_wight(d),
            SoundId::ShieldKnock => shield_knock(d),
            SoundId::ShieldBreak => shield_break(d),
            SoundId::NoticeSpider => notice_spider(d),
            SoundId::TellSpider => tell_spider(d),
            SoundId::DartSpider => dart_spider(d),
            SoundId::DeathSpider => death_spider(d),
            SoundId::IdleSpider => idle_spider(d),
            SoundId::NoticeImp => notice_imp(d),
            SoundId::TellImp => tell_imp(d),
            SoundId::DeathImp => death_imp(d),
            SoundId::IdleImp => idle_imp(d),
            SoundId::GatherImp => gather_imp(d),
            SoundId::ThrowImp => throw_imp(d),
            SoundId::GobLands => gob_lands(d),
            SoundId::Singe => singe(d),
            SoundId::NoticeGaoler => notice_gaoler(d),
            SoundId::TellGaoler => tell_gaoler(d),
            SoundId::DeathGaoler => death_gaoler(d),
            SoundId::IdleGaoler => idle_gaoler(d),
            SoundId::HookWhirl => hook_whirl(d),
            SoundId::HookThrow => hook_throw(d),
            SoundId::HookBite => hook_bite(d),
            SoundId::HookFall => hook_fall(d),
            SoundId::RestShort => rest_short(d),
            SoundId::RestLong => rest_long(d),
            SoundId::RiseShort => rise_short(d),
            SoundId::RiseLong => rise_long(d),
            SoundId::FadeShort => fade_short(d),
            SoundId::FadeLong => fade_long(d),
            SoundId::PalmStrike => palm_strike(d),
            SoundId::PalmCrack => palm_crack(d),
            SoundId::PalmSlam => palm_slam(d),
            SoundId::IronBreath => iron_breath(d),
            SoundId::IronBody => iron_body(d),
            SoundId::IronSpent => iron_spent(d),
            SoundId::ForceLoosed => force_loosed(d),
            SoundId::MasterStroke => master_stroke(d),
            SoundId::MasterArrow => master_arrow(d),
            SoundId::MasterBolt => master_bolt(d),
            SoundId::SecondNature => second_nature(d),
            SoundId::NatureFades => nature_fades(d),
            SoundId::DeathMark => death_mark(d),
            SoundId::MarkSettles => mark_settles(d),
            SoundId::UnbindGather => unbind_gather(d),
            SoundId::RaisedBurst => raised_burst(d),
            SoundId::LungeRush => lunge_rush(d),
            SoundId::LungeThrust => lunge_thrust(d),
            SoundId::EnGarde => en_garde(d),
            SoundId::GuardLowered => guard_lowered(d),
            SoundId::Counter => counter(d),
            SoundId::Shadowstep => shadowstep(d),
            SoundId::ShadowLapses => shadow_lapses(d),
            SoundId::CoupStab => coup_stab(d),
            SoundId::PoisonSpent => poison_spent(d),
            SoundId::Unbound => unbound(d),
            SoundId::DrawInImp => draw_in_imp(d),
            SoundId::GoneImp => gone_imp(d),
            SoundId::TauntImp => taunt_imp(d),
            SoundId::LeverPull => lever_pull(d),
            SoundId::GateOpen => gate_open(d),
            SoundId::DoorUnbar => door_unbar(d),
            SoundId::DoorHeld => door_held(d),
            SoundId::PlateSink => plate_sink(d),
            SoundId::PlateRise => plate_rise(d),
            SoundId::DartRelease => dart_release(d),
            SoundId::DartImpact => dart_impact(d),
            SoundId::DartWall => dart_wall(d),
            SoundId::BiteBlade => blows::bite_blade(d),
            SoundId::BiteAxe => blows::bite_axe(d),
            SoundId::BiteBlunt => blows::bite_blunt(d),
            SoundId::BiteKnife => blows::bite_knife(d),
            SoundId::BiteFist => blows::bite_fist(d),
            SoundId::KillBlow => blows::kill_blow(d),
            SoundId::HeavyDraw => blows::heavy_draw(d),
            SoundId::HurtSkeleton => hurts::hurt_skeleton(d),
            SoundId::HurtGhoul => hurts::hurt_ghoul(d),
            SoundId::HurtBrute => hurts::hurt_brute(d),
            SoundId::HurtLord => hurts::hurt_lord(d),
            SoundId::HurtBloat => hurts::hurt_bloat(d),
            SoundId::HurtRat => hurts::hurt_rat(d),
            SoundId::HurtGuardian => hurts::hurt_guardian(d),
            SoundId::HurtAbbot => hurts::hurt_abbot(d),
            SoundId::HurtBroodmother => hurts::hurt_broodmother(d),
            SoundId::HurtTroll => hurts::hurt_troll(d),
            SoundId::HurtWight => hurts::hurt_wight(d),
            SoundId::HurtSpider => hurts::hurt_spider(d),
            SoundId::HurtImp => hurts::hurt_imp(d),
            SoundId::HurtGaoler => hurts::hurt_gaoler(d),
            SoundId::StepBone => hurts::step_bone(d),
            SoundId::StepClaw => hurts::step_claw(d),
            SoundId::StepBoot => hurts::step_boot(d),
            SoundId::StepGiant => hurts::step_giant(d),
            SoundId::StepPatter => hurts::step_patter(d),
            SoundId::HandlePlate => handling::handle_plate(d),
            SoundId::HandleMail => handling::handle_mail(d),
            SoundId::HandleLeather => handling::handle_leather(d),
            SoundId::HandleCloth => handling::handle_cloth(d),
            SoundId::HandleBlade => handling::handle_blade(d),
            SoundId::HandleWood => handling::handle_wood(d),
            SoundId::HandleJewel => handling::handle_jewel(d),
            SoundId::HandleGlass => handling::handle_glass(d),
            SoundId::PackOpen => handling::pack_open(d),
            SoundId::PackClose => handling::pack_close(d),
            SoundId::UiMove => handling::ui_move(d),
            SoundId::UiPress => handling::ui_press(d),
            SoundId::DropRare => handling::drop_rare(d),
            SoundId::DropEpic => handling::drop_epic(d),
            SoundId::DropLegendary => handling::drop_legendary(d),
            SoundId::StepGrit => ground::step_grit(d),
            SoundId::StepCinder => ground::step_cinder(d),
            SoundId::StepCobble => ground::step_cobble(d),
            SoundId::WornPlate => ground::worn_plate(d),
            SoundId::WornMail => ground::worn_mail(d),
            SoundId::WornLeather => ground::worn_leather(d),
            SoundId::Heartbeat => ground::heartbeat(d),
            SoundId::TellLord => tell_lord(d),
            SoundId::IdleLord => idle_lord(d),
            SoundId::TellAbbot => tell_abbot(d),
            SoundId::TellBroodmother => tell_broodmother(d),
            SoundId::IdleBroodmother => idle_broodmother(d),
            SoundId::TellTroll => tell_troll(d),
            SoundId::IdleTroll => idle_troll(d),
            SoundId::FrostBurst => flasks::frost_burst(d),
            SoundId::CandleLit => flasks::candle_lit(d),
            SoundId::ChartOpened => flasks::chart_opened(d),
            SoundId::OilWiped => flasks::oil_wiped(d),
            SoundId::NoticeMimic => mimic::notice_mimic(d),
            SoundId::TellMimic => mimic::tell_mimic(d),
            SoundId::DeathMimic => mimic::death_mimic(d),
            SoundId::IdleMimic => mimic::idle_mimic(d),
            SoundId::HurtMimic => mimic::hurt_mimic(d),
            SoundId::NoticeMourner => mourner::notice_mourner(d),
            SoundId::TellMourner => mourner::tell_mourner(d),
            SoundId::DeathMourner => mourner::death_mourner(d),
            SoundId::IdleMourner => mourner::idle_mourner(d),
            SoundId::HurtMourner => mourner::hurt_mourner(d),
            SoundId::KeenMourner => mourner::keen_mourner(d),
            SoundId::KeenLoosed => mourner::keen_loosed(d),
            SoundId::NoticeGrub => grub::notice_grub(d),
            SoundId::TellGrub => grub::tell_grub(d),
            SoundId::DeathGrub => grub::death_grub(d),
            SoundId::IdleGrub => grub::idle_grub(d),
            SoundId::HurtGrub => grub::hurt_grub(d),
            SoundId::DiveGrub => grub::dive_grub(d),
            SoundId::RumbleGrub => grub::rumble_grub(d),
            SoundId::EruptGrub => grub::erupt_grub(d),
            SoundId::NoticeGolem => golem::notice_golem(d),
            SoundId::TellGolem => golem::tell_golem(d),
            SoundId::DeathGolem => golem::death_golem(d),
            SoundId::IdleGolem => golem::idle_golem(d),
            SoundId::HurtGolem => golem::hurt_golem(d),
            SoundId::HeaveGolem => golem::heave_golem(d),
            SoundId::StokeGolem => golem::stoke_golem(d),
            SoundId::NoticeDrake => drake::notice_drake(d),
            SoundId::TellDrake => drake::tell_drake(d),
            SoundId::DeathDrake => drake::death_drake(d),
            SoundId::IdleDrake => drake::idle_drake(d),
            SoundId::HurtDrake => drake::hurt_drake(d),
            SoundId::BraceDrake => drake::brace_drake(d),
            SoundId::InhaleDrake => drake::inhale_drake(d),
            SoundId::BreathDrake => drake::breath_drake(d),
            SoundId::CallDrake => drake::call_drake(d),
            SoundId::AltarTouched => altars::altar_touched(d),
            SoundId::BargainStruck => altars::bargain_struck(d),
            SoundId::GraveRefused => altars::grave_refused(d),
            SoundId::SpikesUp => traps::spikes_up(d),
            SoundId::JetLit => traps::jet_lit(d),
            SoundId::GasVented => traps::gas_vented(d),
            SoundId::GasLit => traps::gas_lit(d),
            SoundId::TorchSnuffed => traps::torch_snuffed(d),
        };
        finish(raw, self.level())
    }
}

/// What the variants of a sound measure on average: the numbers the
/// recipes' own tests judge them by.
#[cfg(test)]
#[derive(Debug, Clone, Copy)]
struct Mean {
    /// Shares of the energy below 250 Hz, from 250 Hz to 2 kHz, and above.
    low: f32,
    mid: f32,
    high: f32,
    /// The spectrum's centre of mass, in Hz.
    centroid: f32,
    seconds: f32,
}

#[cfg(test)]
fn mean(id: SoundId) -> Mean {
    let all: Vec<super::analysis::Stats> = (0..id.variants())
        .map(|v| super::analysis::measure(&id.render(v)))
        .collect();
    let n = all.len() as f32;
    let avg = |f: fn(&super::analysis::Stats) -> f32| all.iter().map(f).sum::<f32>() / n;
    Mean {
        low: avg(|s| s.low),
        mid: avg(|s| s.mid),
        high: avg(|s| s.high),
        centroid: avg(|s| s.centroid),
        seconds: avg(|s| s.seconds),
    }
}
