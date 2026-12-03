//! Les 50 pilotes, les 50 karts et les 50 circuits de TURBIX : tout ce qui ne se traduit
//! pas (noms, espèces, couleurs, formes, tracés). Les mots qui se traduisent (espèces,
//! spécialités, formes, mondes) sont dans `i18n.rs`, désignés ici par leur numéro.

use std::f32::consts::{PI, TAU};

// ----- Pilotes -----------------------------------------------------------------------

/// Les espèces : numéro dans `Texts::species`.
pub mod sp {
    pub const FOX: usize = 0;
    pub const CAT: usize = 1;
    pub const ROBOT: usize = 2;
    pub const SHEEP: usize = 3;
    pub const DRAGON: usize = 4;
    pub const FROG: usize = 5;
    pub const TURTLE: usize = 6;
    pub const RACCOON: usize = 7;
    pub const OWL: usize = 8;
    pub const HAMSTER: usize = 9;
    pub const RABBIT: usize = 10;
    pub const TIGER: usize = 11;
    pub const BEAR: usize = 12;
    pub const PANDA: usize = 13;
    pub const CHICKEN: usize = 14;
    pub const DUCK: usize = 15;
    pub const PENGUIN: usize = 16;
    pub const DOG: usize = 17;
    pub const MOUSE: usize = 18;
    pub const CROCODILE: usize = 19;
    pub const PIG: usize = 20;
    pub const COW: usize = 21;
    pub const ALIEN: usize = 22;
    pub const BEE: usize = 23;
    pub const SHARK: usize = 24;
    pub const UNICORN: usize = 25;
    pub const YETI: usize = 26;
    pub const KOALA: usize = 27;
    pub const MONKEY: usize = 28;
    pub const LION: usize = 29;
    pub const MOLE: usize = 30;
    pub const OCTOPUS: usize = 31;
    pub const CHAMELEON: usize = 32;
    pub const DINO: usize = 33;
    pub const GHOST: usize = 34;
    pub const BEAVER: usize = 35;
    pub const SQUIRREL: usize = 36;
    pub const FLAMINGO: usize = 37;
    pub const AXOLOTL: usize = 38;
    pub const GOAT: usize = 39;
    pub const WOLF: usize = 40;
    pub const SEAL: usize = 41;
    pub const LLAMA: usize = 42;
    pub const SLOTH: usize = 43;
    pub const SNAIL: usize = 44;
    pub const COUNT: usize = 45;
}

/// Les oreilles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ears {
    None,
    Pointy,
    Long,
    Round,
    Floppy,
    Small,
    Big,
    Fins,
    Frills,
    Tufts,
}

/// Le museau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Snout {
    None,
    Nose,
    Muzzle,
    Beak,
    Pig,
    Long,
}

/// La queue.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tail {
    None,
    Thin,
    Fluffy,
    Puff,
    Thick,
    Curly,
    Flat,
    Stinger,
}

/// Les signes particuliers, combinables.
pub mod ex {
    pub const HORN: u32 = 1;
    pub const HORNS: u32 = 1 << 1;
    pub const ANTENNAE: u32 = 1 << 2;
    pub const MANE: u32 = 1 << 3;
    pub const SHELL: u32 = 1 << 4;
    pub const SPIKES: u32 = 1 << 5;
    pub const CREST: u32 = 1 << 6;
    pub const FIN: u32 = 1 << 7;
    pub const MASK: u32 = 1 << 8;
    pub const WINGS: u32 = 1 << 9;
    pub const VISOR: u32 = 1 << 10;
    pub const TENTACLES: u32 = 1 << 11;
    pub const STALKS: u32 = 1 << 12;
    pub const NECK: u32 = 1 << 13;
    pub const FLOAT: u32 = 1 << 14;
    pub const STRIPES: u32 = 1 << 15;
    pub const SPOTS: u32 = 1 << 16;
    pub const TEETH: u32 = 1 << 17;
    pub const SHAGGY: u32 = 1 << 18;
    pub const EYEPATCH: u32 = 1 << 19;
}

/// Une espèce : oreilles, museau, queue, signes particuliers, et la forme de la tête
/// (largeur, hauteur, profondeur).
#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub ears: Ears,
    pub snout: Snout,
    pub tail: Tail,
    pub extras: u32,
    pub head: (f32, f32, f32),
}

const fn s(ears: Ears, snout: Snout, tail: Tail, extras: u32, head: (f32, f32, f32)) -> Species {
    Species {
        ears,
        snout,
        tail,
        extras,
        head,
    }
}

use Ears as E;
use Snout as N;
use Tail as T;

pub const SPECIES: [Species; sp::COUNT] = [
    s(E::Pointy, N::Muzzle, T::Fluffy, 0, (1.0, 0.95, 1.0)),
    s(E::Pointy, N::Nose, T::Thin, 0, (1.05, 0.95, 1.0)),
    s(
        E::None,
        N::None,
        T::None,
        ex::ANTENNAE | ex::VISOR,
        (1.0, 0.9, 1.0),
    ),
    s(E::Floppy, N::Nose, T::Puff, ex::SHAGGY, (1.0, 1.0, 1.0)),
    s(
        E::Small,
        N::Long,
        T::Thick,
        ex::HORNS | ex::SPIKES | ex::WINGS,
        (1.0, 0.95, 1.05),
    ),
    s(E::None, N::None, T::None, 0, (1.15, 0.85, 1.0)),
    s(E::None, N::Nose, T::None, ex::SHELL, (1.0, 0.95, 1.05)),
    s(
        E::Pointy,
        N::Muzzle,
        T::Fluffy,
        ex::MASK | ex::STRIPES,
        (1.05, 0.95, 1.0),
    ),
    s(E::Tufts, N::Beak, T::None, ex::WINGS, (1.05, 1.0, 1.0)),
    s(E::Small, N::Nose, T::None, 0, (1.15, 1.0, 1.0)),
    s(E::Long, N::Nose, T::Puff, 0, (1.0, 1.0, 1.0)),
    s(E::Round, N::Muzzle, T::Thin, ex::STRIPES, (1.05, 0.95, 1.0)),
    s(E::Round, N::Muzzle, T::Puff, 0, (1.05, 1.0, 1.0)),
    s(
        E::Round,
        N::Muzzle,
        T::Puff,
        ex::SPOTS | ex::EYEPATCH,
        (1.05, 1.0, 1.0),
    ),
    s(
        E::None,
        N::Beak,
        T::Puff,
        ex::CREST | ex::WINGS,
        (1.0, 1.0, 1.0),
    ),
    s(E::None, N::Beak, T::Puff, ex::WINGS, (1.0, 1.0, 1.0)),
    s(E::None, N::Beak, T::None, ex::WINGS, (1.0, 1.05, 1.0)),
    s(E::Floppy, N::Muzzle, T::Thin, 0, (1.0, 0.95, 1.0)),
    s(E::Big, N::Nose, T::Thin, 0, (1.0, 0.95, 1.0)),
    s(
        E::None,
        N::Long,
        T::Thick,
        ex::SPIKES | ex::TEETH,
        (1.0, 0.85, 1.1),
    ),
    s(E::Small, N::Pig, T::Curly, 0, (1.1, 0.95, 1.0)),
    s(
        E::Small,
        N::Pig,
        T::Thin,
        ex::HORNS | ex::SPOTS,
        (1.05, 1.0, 1.05),
    ),
    s(E::None, N::None, T::None, ex::ANTENNAE, (1.1, 1.15, 1.0)),
    s(
        E::None,
        N::None,
        T::Stinger,
        ex::ANTENNAE | ex::STRIPES | ex::WINGS,
        (1.0, 1.0, 1.0),
    ),
    s(
        E::Fins,
        N::Long,
        T::Thick,
        ex::FIN | ex::TEETH,
        (1.0, 0.9, 1.1),
    ),
    s(
        E::Pointy,
        N::Muzzle,
        T::Fluffy,
        ex::HORN | ex::MANE,
        (1.0, 1.0, 1.05),
    ),
    s(
        E::Small,
        N::Nose,
        T::None,
        ex::SHAGGY | ex::HORNS,
        (1.1, 1.05, 1.0),
    ),
    s(E::Big, N::Nose, T::None, 0, (1.05, 0.95, 1.0)),
    s(E::Round, N::Muzzle, T::Thin, 0, (1.0, 0.95, 1.0)),
    s(E::Round, N::Muzzle, T::Thin, ex::MANE, (1.0, 0.95, 1.0)),
    s(E::None, N::Pig, T::Thin, 0, (1.0, 0.9, 1.1)),
    s(E::None, N::None, T::None, ex::TENTACLES, (1.05, 1.15, 1.0)),
    s(
        E::None,
        N::None,
        T::Curly,
        ex::CREST | ex::SPOTS,
        (1.0, 1.0, 1.05),
    ),
    s(E::None, N::Long, T::Thick, ex::SPIKES, (1.0, 0.95, 1.1)),
    s(E::None, N::None, T::None, ex::FLOAT, (1.0, 1.1, 1.0)),
    s(E::Small, N::Muzzle, T::Flat, ex::TEETH, (1.05, 0.95, 1.0)),
    s(E::Tufts, N::Nose, T::Fluffy, 0, (1.0, 1.0, 1.0)),
    s(
        E::None,
        N::Beak,
        T::Puff,
        ex::NECK | ex::WINGS,
        (0.95, 1.0, 1.0),
    ),
    s(E::Frills, N::None, T::Thick, ex::SPOTS, (1.15, 0.9, 1.0)),
    s(E::Floppy, N::Muzzle, T::Puff, ex::HORNS, (1.0, 1.0, 1.05)),
    s(E::Pointy, N::Muzzle, T::Fluffy, 0, (1.0, 0.95, 1.05)),
    s(E::None, N::Nose, T::Thick, 0, (1.05, 0.95, 1.05)),
    s(
        E::Long,
        N::Muzzle,
        T::Puff,
        ex::NECK | ex::SHAGGY,
        (0.95, 1.05, 1.0),
    ),
    s(
        E::Small,
        N::Nose,
        T::None,
        ex::MASK | ex::SHAGGY,
        (1.05, 1.0, 1.0),
    ),
    s(
        E::None,
        N::None,
        T::None,
        ex::SHELL | ex::STALKS,
        (1.0, 1.0, 1.0),
    ),
];

/// Les chapeaux et accessoires de tête.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hat {
    None,
    Cap,
    Beanie,
    Crown,
    Bow,
    Goggles,
    Headband,
    TopHat,
    Propeller,
    Flower,
    Bandana,
    Headphones,
    Glasses,
    Helmet,
}

/// Un pilote : nom, espèce, couleurs (fourrure, ventre, tenue, gants), accessoire,
/// spécialité (numéro dans `Texts::roles`) et catégorie (0 léger, 1 moyen, 2 lourd).
#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub name: &'static str,
    pub species: usize,
    pub fur: u32,
    pub belly: u32,
    pub outfit: u32,
    pub gloves: u32,
    pub hat: Hat,
    pub role: usize,
    pub class: usize,
}

#[allow(clippy::too_many_arguments)]
const fn c(
    name: &'static str,
    species: usize,
    fur: u32,
    belly: u32,
    outfit: u32,
    gloves: u32,
    hat: Hat,
    role: usize,
    class: usize,
) -> Character {
    Character {
        name,
        species,
        fur,
        belly,
        outfit,
        gloves,
        hat,
        role,
        class,
    }
}

use Hat as H;

pub const CHARACTERS: [Character; 50] = [
    c(
        "Blaze",
        sp::FOX,
        0xff6a1f,
        0xfff1dc,
        0xd81b3c,
        0xffffff,
        H::Goggles,
        0,
        1,
    ),
    c(
        "Nova",
        sp::CAT,
        0x9b7bff,
        0xf4eeff,
        0x2fe6ff,
        0xffffff,
        H::Helmet,
        17,
        0,
    ),
    c(
        "Rivet",
        sp::ROBOT,
        0xc9ccd6,
        0x7a8090,
        0xff8a1f,
        0x2b2350,
        H::None,
        20,
        2,
    ),
    c(
        "Kumo",
        sp::SHEEP,
        0xffffff,
        0xffd9e8,
        0x2fb8ff,
        0x2fb8ff,
        H::Beanie,
        23,
        1,
    ),
    c(
        "Pepper",
        sp::DRAGON,
        0xff3d6e,
        0xffd23f,
        0x2b2350,
        0xffd23f,
        H::None,
        1,
        2,
    ),
    c(
        "Volta",
        sp::FROG,
        0x8ee03a,
        0xf4ffd6,
        0xffd23f,
        0xffd23f,
        H::Headband,
        5,
        0,
    ),
    c(
        "Moss",
        sp::TURTLE,
        0x47b86b,
        0xf2e6b8,
        0x7a4b2a,
        0xf2e6b8,
        H::Flower,
        2,
        2,
    ),
    c(
        "Ziggy",
        sp::RACCOON,
        0x8f8f9e,
        0xeeeeee,
        0xff2e88,
        0x1b1b24,
        H::Headphones,
        21,
        1,
    ),
    c(
        "Bibou",
        sp::OWL,
        0xa86b3c,
        0xf7e2c2,
        0x2b6cff,
        0xffd23f,
        H::Glasses,
        9,
        1,
    ),
    c(
        "Gnocchi",
        sp::HAMSTER,
        0xf0a860,
        0xfff4e0,
        0xff4f9a,
        0xffffff,
        H::Bow,
        13,
        0,
    ),
    c(
        "Pistache",
        sp::RABBIT,
        0xf6f2e8,
        0xffd0e0,
        0x7fd36b,
        0x7fd36b,
        H::Bandana,
        6,
        0,
    ),
    c(
        "Rayure",
        sp::TIGER,
        0xff9a2e,
        0xffffff,
        0x1b1b24,
        0xffffff,
        H::Headband,
        17,
        1,
    ),
    c(
        "Moka",
        sp::BEAR,
        0x8a5a3a,
        0xe8c9a0,
        0xd81b3c,
        0xffffff,
        H::Cap,
        18,
        2,
    ),
    c(
        "Bambou",
        sp::PANDA,
        0xffffff,
        0xffffff,
        0x3dbb6b,
        0x1b1b24,
        H::Bandana,
        11,
        2,
    ),
    c(
        "Cocotte",
        sp::CHICKEN,
        0xffffff,
        0xfff4d6,
        0xff8a1f,
        0xffd23f,
        H::Bow,
        10,
        0,
    ),
    c(
        "Flaque",
        sp::DUCK,
        0xffd23f,
        0xfff4b0,
        0x2b6cff,
        0xff8a1f,
        H::Cap,
        23,
        0,
    ),
    c(
        "Glagla",
        sp::PENGUIN,
        0x23284a,
        0xffffff,
        0xff3d3d,
        0xffd23f,
        H::Beanie,
        11,
        1,
    ),
    c(
        "Nugget",
        sp::DOG,
        0xe2a35a,
        0xfff1dc,
        0x2b6cff,
        0xffffff,
        H::Cap,
        7,
        1,
    ),
    c(
        "Biscotte",
        sp::DOG,
        0xf08c3a,
        0xffffff,
        0x9b5cff,
        0xffffff,
        H::Crown,
        22,
        0,
    ),
    c(
        "Fromi",
        sp::MOUSE,
        0xb8b3c8,
        0xffe4ec,
        0xffd23f,
        0xffffff,
        H::Propeller,
        3,
        0,
    ),
    c(
        "Kroko",
        sp::CROCODILE,
        0x3aa35a,
        0xf0e9a0,
        0xff8a1f,
        0xffffff,
        H::Cap,
        14,
        2,
    ),
    c(
        "Truffe",
        sp::PIG,
        0xffa8c8,
        0xffe0ec,
        0x2fb8ff,
        0xffffff,
        H::TopHat,
        12,
        1,
    ),
    c(
        "Caramel",
        sp::COW,
        0xffffff,
        0xffd9c0,
        0xd81b3c,
        0xffd23f,
        H::Flower,
        19,
        2,
    ),
    c(
        "Zarbi",
        sp::ALIEN,
        0x6ff0b0,
        0xd6fff0,
        0x9b5cff,
        0x9b5cff,
        H::None,
        3,
        0,
    ),
    c(
        "Miel",
        sp::BEE,
        0xffcc2e,
        0xffffff,
        0x1b1b24,
        0x1b1b24,
        H::Goggles,
        1,
        0,
    ),
    c(
        "Mâchoire",
        sp::SHARK,
        0x5f8fc8,
        0xf2f6ff,
        0xff3d3d,
        0xffffff,
        H::Bandana,
        7,
        2,
    ),
    c(
        "Paillette",
        sp::UNICORN,
        0xfff2ff,
        0xffffff,
        0xff7ad9,
        0x9b5cff,
        H::Crown,
        21,
        0,
    ),
    c(
        "Brrr",
        sp::YETI,
        0xe8f4ff,
        0x9fd0ff,
        0x2fb8ff,
        0x2fb8ff,
        H::Beanie,
        18,
        2,
    ),
    c(
        "Koko",
        sp::KOALA,
        0xa8a8b8,
        0xf2f2f6,
        0x3dbb6b,
        0xffffff,
        H::Headphones,
        23,
        1,
    ),
    c(
        "Ouistiti",
        sp::MONKEY,
        0x9a6234,
        0xf2d0a8,
        0xffd23f,
        0xffffff,
        H::Cap,
        6,
        0,
    ),
    c(
        "Rugi",
        sp::LION,
        0xffb43a,
        0xfff0cc,
        0xd81b3c,
        0xffffff,
        H::Crown,
        22,
        2,
    ),
    c(
        "Taupinette",
        sp::MOLE,
        0x4a3a5a,
        0xffb0c8,
        0xffd23f,
        0xffb0c8,
        H::Helmet,
        2,
        1,
    ),
    c(
        "Ploc",
        sp::OCTOPUS,
        0xff6f9f,
        0xffd0e0,
        0x2fe6ff,
        0xff6f9f,
        H::TopHat,
        3,
        1,
    ),
    c(
        "Kaléido",
        sp::CHAMELEON,
        0x2fd0a0,
        0xd6ff9a,
        0xff2e88,
        0xffffff,
        H::Glasses,
        12,
        0,
    ),
    c(
        "Raptoche",
        sp::DINO,
        0x7ad04a,
        0xfff0a0,
        0xff8a1f,
        0xffffff,
        H::Headband,
        16,
        2,
    ),
    c(
        "Bouh",
        sp::GHOST,
        0xf4f2ff,
        0xffffff,
        0x9b5cff,
        0xf4f2ff,
        H::TopHat,
        8,
        0,
    ),
    c(
        "Bip-Bop",
        sp::ROBOT,
        0xffd23f,
        0x2b2350,
        0x2fe6ff,
        0x2b2350,
        H::Propeller,
        20,
        1,
    ),
    c(
        "Xylo",
        sp::ALIEN,
        0xb07bff,
        0xf0e0ff,
        0xc6ff3d,
        0xc6ff3d,
        H::Glasses,
        17,
        1,
    ),
    c(
        "Planchette",
        sp::BEAVER,
        0x8a5a32,
        0xd9b48a,
        0x2fb8ff,
        0xffffff,
        H::Helmet,
        20,
        2,
    ),
    c(
        "Noisette",
        sp::SQUIRREL,
        0xd8742e,
        0xfff0d6,
        0x3dbb6b,
        0xffffff,
        H::Bandana,
        2,
        0,
    ),
    c(
        "Rosalie",
        sp::FLAMINGO,
        0xff8fc0,
        0xffd6e8,
        0xffffff,
        0xffffff,
        H::Flower,
        15,
        0,
    ),
    c(
        "Axel",
        sp::AXOLOTL,
        0xffb0d0,
        0xfff0f6,
        0x2fb8ff,
        0xffb0d0,
        H::None,
        10,
        0,
    ),
    c(
        "Biquette",
        sp::GOAT,
        0xf2ece0,
        0xffffff,
        0xff8a1f,
        0xffffff,
        H::Bow,
        4,
        1,
    ),
    c(
        "Hurlou",
        sp::WOLF,
        0x6f7a90,
        0xe6ecf6,
        0x1b1b24,
        0xffffff,
        H::Glasses,
        0,
        2,
    ),
    c(
        "Plouf",
        sp::SEAL,
        0xb8c4d0,
        0xf2f6fa,
        0xff3d3d,
        0xffffff,
        H::Cap,
        10,
        1,
    ),
    c(
        "Crachouille",
        sp::LLAMA,
        0xf6e6c8,
        0xffffff,
        0xff2e88,
        0xffffff,
        H::Headphones,
        14,
        1,
    ),
    c(
        "Lentissimo",
        sp::SLOTH,
        0xa08a6a,
        0xe8d8b8,
        0x3dbb6b,
        0xffffff,
        H::Headband,
        24,
        1,
    ),
    c(
        "Slalom",
        sp::SNAIL,
        0xb0e070,
        0xf0ffd0,
        0xff8a1f,
        0xffffff,
        H::Helmet,
        9,
        1,
    ),
    c(
        "Minouche",
        sp::CAT,
        0x2b2b38,
        0xffffff,
        0xff2e88,
        0xffffff,
        H::Bow,
        8,
        0,
    ),
    c(
        "Fumerolle",
        sp::DRAGON,
        0x5b6cff,
        0xc6ff3d,
        0xff8a1f,
        0xc6ff3d,
        H::Crown,
        19,
        2,
    ),
];

/// Un nombre pseudo-aléatoire stable pour `(i, salt)`, de 0 à 1.
pub fn hash(i: usize, salt: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(2_654_435_761) ^ salt.wrapping_mul(97_531);
    h ^= h >> 15;
    h = h.wrapping_mul(2_246_822_519);
    h ^= h >> 13;
    (h % 10_000) as f32 / 10_000.0
}

/// Les statistiques d'un pilote (vitesse, accélération, maniabilité, poids), de 1 à 10.
pub fn character_stats(i: usize) -> [u8; 4] {
    let class = CHARACTERS[i].class;
    let base: [f32; 4] = match class {
        0 => [5.0, 8.0, 8.0, 2.5],
        1 => [6.5, 6.5, 6.5, 5.0],
        _ => [8.0, 4.5, 5.0, 8.5],
    };
    let mut out = [0u8; 4];
    for (k, b) in base.into_iter().enumerate() {
        let wobble = (hash(i, k as u32 + 1) - 0.5) * 2.4;
        out[k] = (b + wobble).round().clamp(1.0, 10.0) as u8;
    }
    out
}

/// Le kart préféré et le circuit fétiche d'un pilote.
pub fn favorites(i: usize) -> (usize, usize) {
    ((i * 7 + 3) % 50, (i * 11 + 5) % 50)
}

// ----- Karts -----------------------------------------------------------------------

/// Les formes de kart : numéro dans `Texts::kart_shapes`.
pub const SHAPES: usize = 10;

/// Un kart : nom, forme (0 à 9), couleurs principale et secondaire, style de roues
/// (0 à 4) et décor (0 à 4).
#[derive(Clone, Copy, Debug)]
pub struct Kart {
    pub name: &'static str,
    pub shape: usize,
    pub main: u32,
    pub second: u32,
    pub wheels: usize,
    pub decor: usize,
}

const fn k(
    name: &'static str,
    shape: usize,
    main: u32,
    second: u32,
    wheels: usize,
    decor: usize,
) -> Kart {
    Kart {
        name,
        shape,
        main,
        second,
        wheels,
        decor,
    }
}

pub const KARTS: [Kart; 50] = [
    k("Vroomette", 0, 0xff2e88, 0xffd23f, 0, 0),
    k("Pétaradeur", 0, 0x2fb8ff, 0xffffff, 1, 1),
    k("Tchouk", 0, 0xff8a1f, 0x2b2350, 2, 2),
    k("Bolt Buddy", 0, 0xc6ff3d, 0x2b2350, 3, 3),
    k("Pepperoni", 0, 0xd81b3c, 0xfff1dc, 4, 4),
    k("Zoom Zoom", 1, 0xffffff, 0xff3d3d, 0, 0),
    k("Comète", 1, 0x9b5cff, 0xffd23f, 1, 1),
    k("Pschitt", 1, 0x2fe6ff, 0xff2e88, 2, 2),
    k("Orbiteur", 1, 0xff8a1f, 0xffffff, 3, 3),
    k("Météo", 1, 0x3dbb6b, 0xffd23f, 4, 4),
    k("Bain Moussant", 2, 0xffffff, 0x2fb8ff, 0, 0),
    k("Splash", 2, 0xffd6e8, 0xff2e88, 1, 1),
    k("Glouglou", 2, 0xd6f4ff, 0xffd23f, 2, 2),
    k("Savonnette", 2, 0xf4eeff, 0x9b5cff, 3, 3),
    k("Canard Express", 2, 0xfff4b0, 0xff8a1f, 4, 4),
    k("Banana Split", 3, 0xffd23f, 0x7a4b2a, 0, 0),
    k("Glissade", 3, 0xffe066, 0x3dbb6b, 1, 1),
    k("Peau de Turbo", 3, 0xffcc2e, 0xff2e88, 2, 2),
    k("Régime", 3, 0xfff07a, 0x2fb8ff, 3, 3),
    k("Mûrissime", 3, 0xe8c040, 0x2b2350, 4, 4),
    k("Turbo Basket", 4, 0xff3d3d, 0xffffff, 0, 0),
    k("Semelle Folle", 4, 0x2fb8ff, 0xffd23f, 1, 1),
    k("Lacet Rapide", 4, 0xc6ff3d, 0x2b2350, 2, 2),
    k("Pointure 50", 4, 0x9b5cff, 0xffffff, 3, 3),
    k("Crampon", 4, 0xff8a1f, 0x2b2350, 4, 4),
    k("Hot Dogger", 5, 0xe8a35a, 0xd84a2a, 0, 0),
    k("Moutarde", 5, 0xf0b870, 0xffd23f, 1, 1),
    k("Ketchup Kart", 5, 0xe8a35a, 0xff3d3d, 2, 2),
    k("Saucisse Sonique", 5, 0xdca060, 0xc6ff3d, 3, 3),
    k("Croque", 5, 0xf2c080, 0x9b5cff, 4, 4),
    k("Earl Grey", 6, 0xffffff, 0x2fb8ff, 0, 0),
    k("Bouilloire", 6, 0xff8a1f, 0xffffff, 1, 1),
    k("Infusion", 6, 0x3dbb6b, 0xffd23f, 2, 2),
    k("Tasse de Turbo", 6, 0xff2e88, 0xffffff, 3, 3),
    k("Camomille", 6, 0xffd23f, 0x9b5cff, 4, 4),
    k("Aileron", 7, 0x5f8fc8, 0xffffff, 0, 0),
    k("Requinquant", 7, 0x8a94a8, 0xff3d3d, 1, 1),
    k("Dents de Scie", 7, 0x2fb8ff, 0xffd23f, 2, 2),
    k("Grand Bleu", 7, 0x2b6cff, 0xc6ff3d, 3, 3),
    k("Mâchouille", 7, 0x9b5cff, 0xffffff, 4, 4),
    k("Boue Boue", 8, 0x7a4b2a, 0xffd23f, 0, 0),
    k("Tout-Terrain", 8, 0x3dbb6b, 0xff8a1f, 1, 1),
    k("Rebond", 8, 0xff3d3d, 0x2b2350, 2, 2),
    k("Gros Pneus", 8, 0xffd23f, 0x2b2350, 3, 3),
    k("Cascadeur", 8, 0x2fe6ff, 0xff2e88, 4, 4),
    k("Soucoupe", 9, 0xc9ccd6, 0x2fe6ff, 0, 0),
    k("Zigzag Zéro", 9, 0x9b5cff, 0xc6ff3d, 1, 1),
    k("Ovni Mini", 9, 0x6ff0b0, 0xff2e88, 2, 2),
    k("Galaxie", 9, 0x2b2350, 0xffd23f, 3, 3),
    k("Bip Bip Spatial", 9, 0xff8a1f, 0x2fe6ff, 4, 4),
];

/// Les statistiques d'un kart (vitesse, accélération, maniabilité, poids), de 1 à 10.
pub fn kart_stats(i: usize) -> [u8; 4] {
    let kart = KARTS[i];
    let shape: [f32; 4] = [
        [6.0, 7.0, 7.0, 5.0],
        [9.0, 5.0, 4.0, 6.0],
        [5.0, 5.0, 6.0, 8.0],
        [6.0, 8.0, 8.0, 3.0],
        [7.0, 7.0, 6.0, 4.0],
        [6.0, 6.0, 5.0, 6.0],
        [5.0, 6.0, 7.0, 6.0],
        [8.0, 6.0, 5.0, 7.0],
        [5.0, 7.0, 6.0, 9.0],
        [8.0, 6.0, 8.0, 3.0],
    ][kart.shape];
    let wheels: [f32; 4] = [
        [0.0, 0.0, 0.0, 0.0],
        [1.0, -1.0, 0.0, 0.0],
        [-1.0, 1.0, 1.0, 0.0],
        [0.0, 1.0, -1.0, 1.0],
        [1.0, 0.0, 1.0, -1.0],
    ][kart.wheels];
    let mut out = [0u8; 4];
    for k in 0..4 {
        out[k] = (shape[k] + wheels[k]).clamp(1.0, 10.0) as u8;
    }
    out
}

// ----- Circuits ------------------------------------------------------------------------

/// Les mondes, dans l'ordre de `Texts::tracks` (îles, ville, forêt, neige, désert,
/// fantastique, industrie, ciel, bonbons, volcans).
pub const WORLDS: usize = 10;

/// L'identifiant CSS de chaque monde.
pub const WORLD_IDS: [&str; WORLDS] = [
    "tropical",
    "future",
    "forest",
    "snow",
    "desert",
    "fantasy",
    "industrial",
    "sky",
    "candy",
    "volcano",
];

/// Les couleurs d'un monde : sol, piste, bordures, décor, ciel (zénith et horizon).
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub ground: u32,
    pub road: u32,
    pub curb: u32,
    pub prop: u32,
    pub prop2: u32,
    pub sky: u32,
    pub horizon: u32,
}

pub const PALETTES: [Palette; WORLDS] = [
    Palette {
        ground: 0xf2d891,
        road: 0x6c6a78,
        curb: 0xff3d6e,
        prop: 0x3dbb6b,
        prop2: 0x8a5a32,
        sky: 0x2fb8ff,
        horizon: 0xbff4ff,
    },
    Palette {
        ground: 0x2b2350,
        road: 0x1b1638,
        curb: 0x2fe6ff,
        prop: 0xff2e88,
        prop2: 0x7b5cff,
        sky: 0x140a33,
        horizon: 0xff6fd8,
    },
    Palette {
        ground: 0x4fae5a,
        road: 0x6a5a4a,
        curb: 0xffd23f,
        prop: 0x2f8a46,
        prop2: 0x7a4b2a,
        sky: 0x6fc8ff,
        horizon: 0xd6ffd0,
    },
    Palette {
        ground: 0xf4f8ff,
        road: 0x7a8aa0,
        curb: 0x2fb8ff,
        prop: 0x3a7a5a,
        prop2: 0xffffff,
        sky: 0x7cc4ff,
        horizon: 0xeaf6ff,
    },
    Palette {
        ground: 0xe9b862,
        road: 0x9a7a5a,
        curb: 0xff8a1f,
        prop: 0x5aa04a,
        prop2: 0xd89a4a,
        sky: 0xff9a3a,
        horizon: 0xffe0a0,
    },
    Palette {
        ground: 0xb070ff,
        road: 0x5a3a8a,
        curb: 0xffd23f,
        prop: 0xff7ad9,
        prop2: 0x2fe6ff,
        sky: 0xff8ad8,
        horizon: 0xffe0ff,
    },
    Palette {
        ground: 0x6a6a74,
        road: 0x3a3a42,
        curb: 0xffd23f,
        prop: 0x9a9aa6,
        prop2: 0xff8a1f,
        sky: 0x5a6a80,
        horizon: 0xffb070,
    },
    Palette {
        ground: 0xffffff,
        road: 0x8a94b0,
        curb: 0xff2e88,
        prop: 0xffffff,
        prop2: 0xffd23f,
        sky: 0x2f8aff,
        horizon: 0xd6f0ff,
    },
    Palette {
        ground: 0xffc0dc,
        road: 0x7a3a2a,
        curb: 0xffffff,
        prop: 0xff3d6e,
        prop2: 0x2fe6ff,
        sky: 0xff9ad0,
        horizon: 0xfff0f8,
    },
    Palette {
        ground: 0x3a2020,
        road: 0x2a1818,
        curb: 0xff4f1f,
        prop: 0x5a2a2a,
        prop2: 0xff8a1f,
        sky: 0x2a0a14,
        horizon: 0xff5a2a,
    },
];

/// Un circuit : nom, monde, difficulté (1 à 3).
#[derive(Clone, Copy, Debug)]
pub struct Circuit {
    pub name: &'static str,
    pub world: usize,
    pub difficulty: u8,
}

const fn t(name: &'static str, world: usize, difficulty: u8) -> Circuit {
    Circuit {
        name,
        world,
        difficulty,
    }
}

pub const CIRCUITS: [Circuit; 50] = [
    t("Coco Cove", 0, 1),
    t("Lagoon Loop", 0, 1),
    t("Palm Panic", 0, 2),
    t("Surf Sprint", 0, 2),
    t("Récif Rapide", 0, 3),
    t("Hyper Highway", 1, 1),
    t("Pixel Plaza", 1, 2),
    t("Holo Harbor", 1, 2),
    t("Maglev Mile", 1, 3),
    t("Néon Nocturne", 1, 3),
    t("Firefly Forest", 2, 1),
    t("Root Rally", 2, 1),
    t("Owl Hollow", 2, 2),
    t("Fern Falls", 2, 2),
    t("Bois Bizarre", 2, 3),
    t("Frosty Peak", 3, 1),
    t("Igloo Alley", 3, 1),
    t("Sled Slope", 3, 2),
    t("Aurora Pass", 3, 3),
    t("Avalanche Run", 3, 3),
    t("Dune Dash", 4, 1),
    t("Cactus Canyon", 4, 2),
    t("Mirage Mesa", 4, 2),
    t("Oasis Ring", 4, 1),
    t("Sphinx Spiral", 4, 3),
    t("Dragon Keep", 5, 2),
    t("Crystal Caves", 5, 2),
    t("Wizard Way", 5, 1),
    t("Rainbow Arch", 5, 3),
    t("Portail Pétillant", 5, 3),
    t("Gear Grinder", 6, 2),
    t("Steam Works", 6, 1),
    t("Crane Chaos", 6, 3),
    t("Conveyor Craze", 6, 2),
    t("Bolt Factory", 6, 3),
    t("Cloud Nine", 7, 1),
    t("Sky Spiral", 7, 2),
    t("Balloon Bash", 7, 1),
    t("Zeppelin Zone", 7, 3),
    t("Stratos Loop", 7, 3),
    t("Choco Canyon", 8, 1),
    t("Lollipop Lane", 8, 1),
    t("Jelly Jump", 8, 2),
    t("Gum Gulch", 8, 2),
    t("Caramel Coast", 8, 3),
    t("Lava Loop", 9, 2),
    t("Magma Mines", 9, 2),
    t("Ember Edge", 9, 3),
    t("Ash Avenue", 9, 1),
    t("Obsidian Oval", 9, 3),
];

/// Une boucle de points (x, z).
type Loop = Vec<(f32, f32)>;

#[cfg(test)]
/// Le rayon de virage le plus serré d'une boucle de points (en mètres).
fn tightest(pts: &[(f32, f32)], step: usize) -> f32 {
    let n = pts.len();
    let mut tight = f32::MAX;
    for k in 0..n {
        let (a, b, c) = (pts[(k + n - step) % n], pts[k], pts[(k + step) % n]);
        let d = |p: (f32, f32), q: (f32, f32)| ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt();
        let area2 = ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
        if area2 > 1e-6 {
            tight = tight.min(d(a, b) * d(b, c) * d(c, a) / (2.0 * area2));
        }
    }
    tight
}

/// Ré-échantillonne une boucle en `n` points également espacés.
fn resample(pts: &[(f32, f32)], n: usize) -> Vec<(f32, f32)> {
    let m = pts.len();
    let mut acc = vec![0.0f32; m + 1];
    for i in 0..m {
        let (a, b) = (pts[i], pts[(i + 1) % m]);
        acc[i + 1] = acc[i] + ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    }
    let total = acc[m];
    let mut out = Vec::with_capacity(n);
    let mut j = 0;
    for i in 0..n {
        let want = i as f32 / n as f32 * total;
        while acc[j + 1] < want {
            j += 1;
        }
        let f = (want - acc[j]) / (acc[j + 1] - acc[j]).max(1e-6);
        let (a, b) = (pts[j], pts[(j + 1) % m]);
        out.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f));
    }
    out
}

/// Le tracé d'un circuit : `n` points également espacés d'une boucle fermée, centrée,
/// d'environ 90 × 48 m (plan `x`, `z`), unique pour chaque circuit et sans croisement.
/// Des points de contrôle tirés au hasard autour du centre (d'autant plus irréguliers que
/// le circuit est difficile) sont reliés par une courbe douce, puis la courbe est lissée
/// jusqu'à ce que son virage le plus serré reste praticable.
pub fn layout(index: usize, n: usize) -> Vec<(f32, f32)> {
    thread_local! {
        static CACHE: std::cell::RefCell<Vec<Option<Loop>>> =
            std::cell::RefCell::new(vec![None; 50]);
    }
    let index = index % 50;
    let base = CACHE.with(|c| {
        c.borrow_mut()[index]
            .get_or_insert_with(|| shape(index))
            .clone()
    });
    resample(&base, n)
}

/// Le tracé dense (240 points) d'un circuit, calculé une fois.
fn shape(index: usize) -> Vec<(f32, f32)> {
    // Un gabarit de tracé (os, U, C, L, rein, dents de scie, peigne, spirale, chicane,
    // M), retourné, étiré et bousculé ; si deux portions de piste se frôlent, on
    // atténue les bousculades et on recommence.
    let mut depth = 1.0;
    loop {
        let pts = resample(&shape_with(index, depth), 240);
        if depth < 0.2 || separated(&pts) {
            break pts_start(pts);
        }
        depth -= 0.25;
    }
}

/// Vrai si deux portions de piste éloignées le long du tracé restent à au moins
/// deux largeurs de piste l'une de l'autre.
fn separated(pts: &[(f32, f32)]) -> bool {
    let n = pts.len();
    let step = (0..n).map(|i| dist(pts[i], pts[(i + 1) % n])).sum::<f32>() / n as f32;
    let apart = (36.0 / step).ceil() as usize;
    (0..n).all(|i| {
        (0..n).all(|j| {
            let gap = i.abs_diff(j).min(n - i.abs_diff(j));
            gap < apart || dist(pts[i], pts[j]) > 2.0 * ROAD + 6.0
        })
    })
}

/// Les gabarits de tracés, dans une boîte de ±1 × ±0,7.
const TEMPLATES: [&[(f32, f32)]; 10] = [
    // L'os.
    &[
        (-1.0, -0.6),
        (-0.35, -0.2),
        (0.35, -0.2),
        (1.0, -0.6),
        (1.0, 0.6),
        (0.35, 0.2),
        (-0.35, 0.2),
        (-1.0, 0.6),
    ],
    // Le U.
    &[
        (-1.0, -0.7),
        (1.0, -0.7),
        (1.0, 0.7),
        (0.35, 0.7),
        (0.35, -0.1),
        (-0.35, -0.1),
        (-0.35, 0.7),
        (-1.0, 0.7),
    ],
    // Le C.
    &[
        (-1.0, -0.7),
        (1.0, -0.7),
        (1.0, -0.22),
        (-0.25, -0.22),
        (-0.25, 0.22),
        (1.0, 0.22),
        (1.0, 0.7),
        (-1.0, 0.7),
    ],
    // Le L.
    &[
        (-1.0, -0.7),
        (1.0, -0.7),
        (1.0, -0.02),
        (0.1, -0.02),
        (0.1, 0.7),
        (-1.0, 0.7),
    ],
    // Le rein.
    &[
        (-1.0, -0.6),
        (0.0, -0.75),
        (1.0, -0.6),
        (1.0, 0.6),
        (0.35, 0.7),
        (0.0, 0.15),
        (-0.35, 0.7),
        (-1.0, 0.6),
    ],
    // Les dents de scie.
    &[
        (-1.0, -0.7),
        (1.0, -0.7),
        (1.0, 0.7),
        (0.5, 0.15),
        (0.0, 0.7),
        (-0.5, 0.15),
        (-1.0, 0.7),
    ],
    // Le peigne.
    &[
        (-1.0, -0.7),
        (1.0, -0.7),
        (1.0, 0.7),
        (0.6, 0.7),
        (0.6, 0.0),
        (0.2, 0.0),
        (0.2, 0.7),
        (-0.2, 0.7),
        (-0.2, 0.0),
        (-0.6, 0.0),
        (-0.6, 0.7),
        (-1.0, 0.7),
    ],
    // La spirale.
    &[
        (-1.0, -0.7),
        (1.0, -0.7),
        (1.0, 0.7),
        (-0.2, 0.7),
        (-0.2, 0.08),
        (0.4, 0.08),
        (0.4, -0.25),
        (-1.0, -0.25),
    ],
    // La chicane.
    &[
        (-1.0, -0.7),
        (-0.1, -0.7),
        (0.1, -0.35),
        (0.3, -0.7),
        (1.0, -0.7),
        (1.0, 0.7),
        (-1.0, 0.7),
    ],
    // Le M.
    &[
        (-1.0, -0.7),
        (-0.45, -0.7),
        (-0.45, 0.2),
        (0.0, -0.25),
        (0.45, 0.2),
        (0.45, -0.7),
        (1.0, -0.7),
        (1.0, 0.7),
        (-1.0, 0.7),
    ],
];

/// Le tracé du circuit `index` : le gabarit, dont chaque coin est arrondi d'un arc de
/// cercle (rayon de 11 à 31 m) relié au suivant par une ligne droite.
fn shape_with(index: usize, depth: f32) -> Vec<(f32, f32)> {
    let template = TEMPLATES[(index * 7 + 3) % TEMPLATES.len()];
    let fx = if hash(index, 30) < 0.5 { -1.0 } else { 1.0 };
    let fy = if hash(index, 31) < 0.5 { -1.0 } else { 1.0 };
    let stretch = 1.15 + hash(index, 40) * 0.4;
    let mut corners: Vec<(f32, f32)> = template
        .iter()
        .enumerate()
        .map(|(j, &(x, y))| {
            let jx = (hash(index, 60 + j as u32) - 0.5) * 0.1 * depth;
            let jy = (hash(index, 80 + j as u32) - 0.5) * 0.1 * depth;
            ((fx * x + jx) * 76.0 * stretch, (fy * y + jy) * 58.0)
        })
        .collect();
    let m = corners.len();
    let mut radius: Vec<f32> = (0..m)
        .map(|k| 11.0 + hash(index, 120 + k as u32) * 20.0)
        .collect();
    let unit = |a: (f32, f32), b: (f32, f32)| {
        let l = dist(a, b).max(1e-4);
        ((b.0 - a.0) / l, (b.1 - a.1) / l)
    };
    let angle = |c: &[(f32, f32)], k: usize| {
        let (u, w) = (unit(c[(k + m - 1) % m], c[k]), unit(c[k], c[(k + 1) % m]));
        (u.0 * w.0 + u.1 * w.1).clamp(-1.0, 1.0).acos()
    };
    // Les arcs doivent tenir sur les côtés : on réduit les rayons trop grands…
    for _ in 0..40 {
        let tangent: Vec<f32> = (0..m)
            .map(|k| radius[k] * (angle(&corners, k) / 2.0).tan())
            .collect();
        let mut fits = true;
        for k in 0..m {
            let side = dist(corners[k], corners[(k + 1) % m]) * 0.92;
            let need = tangent[k] + tangent[(k + 1) % m];
            if need > side {
                let f = side / need;
                radius[k] *= f;
                radius[(k + 1) % m] *= f;
                fits = false;
            }
        }
        if fits {
            break;
        }
    }
    // … et si un virage devient trop serré, tout le tracé grandit.
    let tight = radius.iter().copied().fold(f32::MAX, f32::min);
    if tight < 10.0 {
        let grow = (10.0 / tight).min(1.6);
        for c in &mut corners {
            *c = (c.0 * grow, c.1 * grow);
        }
        for r in &mut radius {
            *r *= grow;
        }
    }
    let mut out = Vec::new();
    for k in 0..m {
        let (a, b, c) = (corners[(k + m - 1) % m], corners[k], corners[(k + 1) % m]);
        let (u, w) = (unit(a, b), unit(b, c));
        let t = radius[k] * (angle(&corners, k) / 2.0).tan();
        let p0 = (b.0 - u.0 * t, b.1 - u.1 * t);
        let p1 = (b.0 + w.0 * t, b.1 + w.1 * t);
        let left = u.0 * w.1 - u.1 * w.0 > 0.0;
        let normal = if left { (-u.1, u.0) } else { (u.1, -u.0) };
        let center = (p0.0 + normal.0 * radius[k], p0.1 + normal.1 * radius[k]);
        let a0 = (p0.1 - center.1).atan2(p0.0 - center.0);
        let a1 = (p1.1 - center.1).atan2(p1.0 - center.0);
        let mut da = a1 - a0;
        while da > PI {
            da -= TAU;
        }
        while da < -PI {
            da += TAU;
        }
        let steps = ((da.abs() * radius[k] / 0.5) as usize).max(2);
        for q in 0..=steps {
            let a = a0 + da * q as f32 / steps as f32;
            out.push((
                center.0 + radius[k] * a.cos(),
                center.1 + radius[k] * a.sin(),
            ));
        }
    }
    out
}

/// Place le départ et le sens de rotation.
fn pts_start(mut pts: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    const DENSE: usize = 240;
    // Le départ est placé au milieu de la plus longue ligne droite.
    let bend = |i: usize| {
        let (a, b, c) = (pts[(i + DENSE - 1) % DENSE], pts[i], pts[(i + 1) % DENSE]);
        let (u, w) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
        (u.0 * w.1 - u.1 * w.0).abs() / (dist(a, b) * dist(b, c)).max(1e-6)
    };
    let straight: Vec<bool> = (0..DENSE).map(|i| bend(i) < 0.004).collect();
    let mut best = (0usize, 0usize);
    for i in 0..DENSE {
        if straight[i] && !straight[(i + DENSE - 1) % DENSE] {
            let run = (0..DENSE)
                .take_while(|&k| straight[(i + k) % DENSE])
                .count();
            if run > best.1 {
                best = (i, run);
            }
        }
    }
    let start = if best.1 > 0 {
        (best.0 + best.1 / 3) % DENSE
    } else {
        (0..DENSE)
            .max_by(|&a, &b| pts[a].0.total_cmp(&pts[b].0))
            .unwrap_or(0)
    };
    pts.rotate_left(start);
    // Sens antihoraire (vu du dessus, `z` vers le bas sur la carte) comme avant.
    let area: f32 = (0..DENSE)
        .map(|i| {
            let (a, b) = (pts[i], pts[(i + 1) % DENSE]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    if area < 0.0 {
        pts[1..].reverse();
    }
    pts
}

/// La longueur d'un circuit, en mètres (tracé à l'échelle du jeu : ×4).
pub fn length(index: usize) -> f32 {
    let pts = layout(index, 240);
    let mut total = 0.0;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        total += ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
    }
    total * 4.0
}

/// La demi-largeur de la piste, en mètres (la course 3D l'utilise aussi).
pub const ROAD: f32 = 3.4;

/// Un passage secret : il quitte la piste au point `from` (fraction du tour), la
/// rejoint en `to`, et suit une courbe douce qui ne croise jamais la piste.
#[derive(Clone, Debug)]
pub struct Secret {
    pub from: f32,
    pub to: f32,
    /// Le chemin, en mètres, du départ à l'arrivée (64 points).
    pub path: Vec<(f32, f32)>,
    /// Les mètres gagnés par rapport à la piste.
    pub saved: f32,
}

fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn polyline_length(pts: &[(f32, f32)]) -> f32 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// Vrai si les segments `ab` et `cd` se croisent.
#[cfg(test)]
fn crosses(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> bool {
    let o = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    o(a, b, c) * o(a, b, d) < 0.0 && o(c, d, a) * o(c, d, b) < 0.0
}

/// Les points (sur 240) où chaque passage secret quitte la piste et la rejoint. Ils ont été
/// choisis une fois pour toutes par [`tests::search_secrets`], qui garde le raccourci le
/// plus intéressant ; [`tests::every_circuit_has_a_secret_passage_and_a_bridge`] vérifie
/// qu'ils restent valides.
const SECRETS: [(u8, u8); 50] = [
    (52, 128),
    (154, 206),
    (52, 124),
    (118, 190),
    (32, 88),
    (112, 196),
    (166, 222),
    (138, 162),
    (20, 80),
    (170, 218),
    (146, 194),
    (20, 84),
    (98, 138),
    (32, 96),
    (56, 108),
    (108, 184),
    (38, 94),
    (154, 206),
    (22, 90),
    (42, 90),
    (146, 190),
    (36, 88),
    (78, 102),
    (76, 140),
    (166, 218),
    (40, 96),
    (148, 200),
    (114, 142),
    (132, 176),
    (118, 154),
    (24, 88),
    (24, 88),
    (142, 166),
    (34, 90),
    (82, 138),
    (34, 102),
    (50, 102),
    (170, 210),
    (34, 86),
    (42, 90),
    (138, 218),
    (164, 212),
    (138, 198),
    (46, 106),
    (150, 202),
    (160, 216),
    (26, 78),
    (24, 72),
    (136, 188),
    (16, 80),
];

/// Le passage secret du circuit `index`.
pub fn secret(index: usize) -> Secret {
    let (i1, i2) = SECRETS[index % 50];
    let pts = layout(index, 240);
    let (path, saved) = shortcut(&pts, i1 as usize, i2 as usize);
    Secret {
        from: i1 as f32 / 240.0,
        to: i2 as f32 / 240.0,
        path,
        saved,
    }
}

fn bezier(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (
        a * p0.0 + b * p1.0 + c * p2.0 + d * p3.0,
        a * p0.1 + b * p1.1 + c * p2.1 + d * p3.1,
    )
}

/// Le raccourci entre les points `i1` et `i2` de la piste : une courbe de Bézier qui
/// bifurque en douceur (à mi-chemin entre l'axe de la piste et la corde), et les mètres
/// qu'elle fait gagner.
fn shortcut(pts: &[(f32, f32)], i1: usize, i2: usize) -> (Vec<(f32, f32)>, f32) {
    let n = pts.len();
    let unit = |v: (f32, f32)| {
        let l = (v.0 * v.0 + v.1 * v.1).sqrt().max(1e-4);
        (v.0 / l, v.1 / l)
    };
    let tangent = |i: usize| {
        let (a, b) = (pts[(i + n - 2) % n], pts[(i + 2) % n]);
        unit((b.0 - a.0, b.1 - a.1))
    };
    let (p1, p2) = (pts[i1], pts[i2]);
    let chord = dist(p1, p2);
    let cd = unit((p2.0 - p1.0, p2.1 - p1.1));
    let (t1, t2) = (tangent(i1), tangent(i2));
    let d1 = unit((t1.0 + cd.0 * 0.8, t1.1 + cd.1 * 0.8));
    let d2 = unit((t2.0 + cd.0 * 0.8, t2.1 + cd.1 * 0.8));
    let k = chord * 0.36;
    let c1 = (p1.0 + d1.0 * k, p1.1 + d1.1 * k);
    let c2 = (p2.0 - d2.0 * k, p2.1 - d2.1 * k);
    let path: Vec<(f32, f32)> = (0..64)
        .map(|j| bezier(p1, c1, c2, p2, j as f32 / 63.0))
        .collect();
    let arc: f32 = (i1..i2).map(|i| dist(pts[i], pts[i + 1])).sum();
    let saved = arc - polyline_length(&path);
    (path, saved)
}

/// Vrai si le raccourci reste loin de la piste (sauf près de ses deux bouts) et ne la
/// croise jamais.
#[cfg(test)]
fn shortcut_is_clear(pts: &[(f32, f32)], i1: usize, i2: usize, path: &[(f32, f32)]) -> bool {
    let n = pts.len();
    let chord = dist(pts[i1], pts[i2]);
    let gap = |m: usize, i: usize| (m as i32 - i as i32).unsigned_abs();
    // Près des deux bouts, le raccourci s'écarte peu à peu de la piste ; ailleurs, il en
    // reste loin (une piste entière et un talus d'écart).
    let clear = path.iter().enumerate().all(|(j, &q)| {
        let t = j as f32 / 63.0;
        let need = (t.min(1.0 - t) * chord * 0.45).min(2.0 * ROAD);
        pts.iter().enumerate().all(|(m, &p)| {
            let near = gap(m, i1).min(gap(m, i2));
            if near < 3 {
                true
            } else if near < 20 {
                need < 1.0 || dist(p, q) > need
            } else {
                dist(p, q) > 2.0 * ROAD + 2.5
            }
        })
    });
    clear
        && !path.windows(2).skip(3).take(57).any(|w| {
            (0..n).any(|m| {
                let near = (m as i32 - i1 as i32).abs() < 5 || (m as i32 - i2 as i32).abs() < 5;
                !near && crosses(w[0], w[1], pts[m], pts[(m + 1) % n])
            })
        })
}

/// Le pont du circuit `index` : son milieu (fraction du tour) et sa demi-longueur. Il est
/// posé sur la portion la plus droite, loin du départ et du passage secret.
pub fn bridge(index: usize) -> (f32, f32) {
    let pts = layout(index, 240);
    let n = pts.len();
    let half = 9usize;
    let sec = secret(index);
    let far = |f: f32, g: f32| {
        let d = (f - g).rem_euclid(1.0);
        d.min(1.0 - d)
    };
    let mut best = (f32::MAX, 0.5);
    for c in half + 20..n - half - 20 {
        let f = c as f32 / n as f32;
        if far(f, sec.from) < 0.08 || far(f, sec.to) < 0.08 || far(f, 0.0) < 0.12 {
            continue;
        }
        // La courbure cumulée sur la fenêtre : plus elle est faible, plus c'est droit.
        let mut bend = 0.0;
        for k in c - half..c + half {
            let (a, b, d) = (pts[k - 1], pts[k], pts[k + 1]);
            let (u, w) = ((b.0 - a.0, b.1 - a.1), (d.0 - b.0, d.1 - b.1));
            bend += (u.0 * w.1 - u.1 * w.0).abs() / (dist(a, b) * dist(b, d)).max(1e-4);
        }
        if bend < best.0 {
            best = (bend, f);
        }
    }
    (best.1, half as f32 / n as f32 * 1.6)
}

/// Le relief de la piste à la fraction de tour `s`, sans le pont : des collines
/// douces (jusqu'à 8 m), plates au départ et autour du pont, qui enjambe une rivière.
pub fn elevation(index: usize, s: f32) -> f32 {
    let difficulty = CIRCUITS[index % 50].difficulty as f32;
    let wave = |n: f32| (1.0 - (TAU * n * s).cos()) / 2.0;
    let hills = (1.0 + hash(index, 400) * 2.0 + difficulty * 0.5) * wave(1.0)
        + hash(index, 401) * 2.0 * wave(2.0)
        + hash(index, 402) * (0.6 + difficulty * 0.3) * wave(3.0);
    let (center, half) = bridge(index);
    let d = ((s - center + 0.5).rem_euclid(1.0) - 0.5).abs();
    let flat = ((d - half * 1.3) / 0.07).clamp(0.0, 1.0);
    hills * flat * flat * (3.0 - 2.0 * flat)
}

/// La hauteur de la piste à la fraction de tour `s` : le relief et le dos d'âne du pont.
pub fn height(index: usize, s: f32) -> f32 {
    let (center, half) = bridge(index);
    let d = (s - center + 0.5).rem_euclid(1.0) - 0.5;
    let bump = if d.abs() >= half {
        0.0
    } else {
        2.2 * 0.5 * (1.0 + (d / half * PI).cos())
    };
    elevation(index, s) + bump
}

/// La transformation mètres → boîte SVG de `size` (avec une marge) du circuit `index`.
fn svg_map(index: usize, size: f32) -> impl Fn((f32, f32)) -> (f32, f32) {
    let pts = layout(index, 96);
    let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for &(x, y) in &pts {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    let margin = size * 0.12;
    let scale = (size - 2.0 * margin) / (hi.0 - lo.0).max(hi.1 - lo.1);
    let ox = (size - (hi.0 - lo.0) * scale) / 2.0;
    let oy = (size - (hi.1 - lo.1) * scale) / 2.0;
    move |(x, y)| ((x - lo.0) * scale + ox, (y - lo.1) * scale + oy)
}

fn svg_polyline(pts: &[(f32, f32)], map: impl Fn((f32, f32)) -> (f32, f32), close: bool) -> String {
    let mut d = String::new();
    for (i, &p) in pts.iter().enumerate() {
        let (px, py) = map(p);
        d.push_str(&format!(
            "{}{px:.1} {py:.1}",
            if i == 0 { "M" } else { "L" }
        ));
    }
    if close {
        d.push('Z');
    }
    d
}

/// Le tracé en chemin SVG, dans une boîte de `size` × `size`, avec une marge.
pub fn svg_path(index: usize, size: f32) -> String {
    svg_polyline(&layout(index, 96), svg_map(index, size), true)
}

/// Le passage secret en chemin SVG, dans la même boîte que [`svg_path`].
pub fn svg_secret(index: usize, size: f32) -> String {
    let path = secret(index).path;
    let thin: Vec<(f32, f32)> = path
        .iter()
        .step_by(3)
        .copied()
        .chain(path.last().copied())
        .collect();
    svg_polyline(&thin, svg_map(index, size), false)
}

/// Le pont en chemin SVG, dans la même boîte que [`svg_path`].
pub fn svg_bridge(index: usize, size: f32) -> String {
    let pts = layout(index, 240);
    let (center, half) = bridge(index);
    let from = ((center - half) * 240.0) as usize;
    let to = ((center + half) * 240.0) as usize;
    svg_polyline(&pts[from..=to.min(239)], svg_map(index, size), false)
}

/// Le point de départ du tracé SVG (pour le drapeau).
pub fn svg_start(index: usize, size: f32) -> (f32, f32) {
    svg_map(index, size)(layout(index, 96)[0])
}

/// Le milieu du passage secret dans la boîte SVG (pour l'étoile).
pub fn svg_secret_mid(index: usize, size: f32) -> (f32, f32) {
    let path = secret(index).path;
    svg_map(index, size)(path.get(path.len() / 2).copied().unwrap_or((0.0, 0.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_unique() {
        for list in [
            CHARACTERS.iter().map(|c| c.name).collect::<Vec<_>>(),
            KARTS.iter().map(|k| k.name).collect(),
            CIRCUITS.iter().map(|c| c.name).collect(),
        ] {
            let mut sorted = list.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(sorted.len(), 50);
        }
    }

    #[test]
    fn each_world_has_five_circuits() {
        for w in 0..WORLDS {
            assert_eq!(
                CIRCUITS.iter().filter(|c| c.world == w).count(),
                5,
                "monde {w}"
            );
        }
        for (i, c) in CHARACTERS.iter().enumerate() {
            assert!(c.species < sp::COUNT, "{i}");
            assert!(c.class < 3);
        }
    }

    /// Cherche, pour chaque circuit, le meilleur passage secret, et affiche la table
    /// `SECRETS` (`cargo test --release search_secrets -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn search_secrets() {
        let mut table = Vec::new();
        for index in 0..50 {
            let pts = layout(index, 240);
            let n = pts.len();
            let spacing = polyline_length(&pts) / n as f32;
            let mut best: Option<(f32, usize, usize)> = None;
            for gap in (24..=104).step_by(4) {
                for i1 in (12..n - 12 - gap).step_by(2) {
                    let i2 = i1 + gap;
                    let chord = dist(pts[i1], pts[i2]);
                    if chord > gap as f32 * spacing * 0.72 || chord < 12.0 {
                        continue;
                    }
                    let (path, saved) = shortcut(&pts, i1, i2);
                    let total = spacing * n as f32;
                    if saved < 8.0
                        || saved > 0.16 * total
                        || !shortcut_is_clear(&pts, i1, i2, &path)
                    {
                        continue;
                    }
                    let score = saved.min(40.0) * (0.6 + 0.8 * hash(index, 300 + i1 as u32));
                    if best.is_none_or(|(s, _, _)| score > s) {
                        best = Some((score, i1, i2));
                    }
                }
            }
            let (_, i1, i2) = best.unwrap_or_else(|| panic!("circuit {index} : aucun raccourci"));
            table.push(format!("({i1}, {i2})"));
        }
        println!("SECRETS = [{}]", table.join(", "));
    }

    #[test]
    fn every_circuit_has_a_secret_passage_and_a_bridge() {
        for (i, &(i1, i2)) in SECRETS.iter().enumerate() {
            let sec = secret(i);
            let pts = layout(i, 240);
            assert!(
                shortcut_is_clear(&pts, i1 as usize, i2 as usize, &sec.path),
                "circuit {i} : passage secret invalide"
            );
            assert!(sec.saved > 6.0, "circuit {i} : {} m gagnés", sec.saved);
            assert!(
                sec.saved < 0.17 * length(i) / 4.0,
                "circuit {i} : raccourci trop long"
            );
            assert!(sec.from < sec.to);
            let (center, half) = bridge(i);
            assert!(half > 0.0 && center > 0.05 && center < 0.95, "{i}");
            assert!(height(i, center) > 2.0);
            assert!(
                elevation(i, center).abs() < 1e-3,
                "{i} : le pont est au ras de l'eau"
            );
            assert!(height(i, 0.0).abs() < 1e-3);
            let top = (0..100)
                .map(|k| elevation(i, k as f32 / 100.0))
                .fold(0.0, f32::max);
            assert!(top > 1.0 && top < 9.0, "{i} : {top} m");
        }
    }

    #[test]
    fn layouts_are_closed_and_do_not_cross() {
        let pts_dense = |i: usize| layout(i, 240);
        for i in 0..50 {
            let pts = layout(i, 120);
            // Aucun segment non voisin ne se croise.
            let seg = |k: usize| (pts[k], pts[(k + 1) % pts.len()]);
            let cross = |(a, b): ((f32, f32), (f32, f32)), (c, d): ((f32, f32), (f32, f32))| {
                let o = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
                    (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
                };
                o(a, b, c) * o(a, b, d) < 0.0 && o(c, d, a) * o(c, d, b) < 0.0
            };
            for a in 0..pts.len() {
                for b in a + 2..pts.len() {
                    if a == 0 && b == pts.len() - 1 {
                        continue;
                    }
                    assert!(!cross(seg(a), seg(b)), "le circuit {i} se croise");
                }
            }
            let len = length(i);
            assert!(len > 1700.0 && len < 4600.0, "{i} : {len}");
            assert!(separated(&pts_dense(i)), "le circuit {i} se frôle");
            assert!(svg_path(i, 100.0).ends_with('Z'));
        }
        // Les virages restent assez larges pour une piste de 6,8 m (pas de repli).
        let tightest = (0..50)
            .map(|i| super::tightest(&layout(i, 480), 6))
            .fold(f32::MAX, f32::min);
        println!("rayon de virage minimal : {tightest:.1} m");
        assert!(tightest > 9.0, "virage trop serré : {tightest} m");
        for k in 0..50 {
            for s in kart_stats(k).into_iter().chain(character_stats(k)) {
                assert!((1..=10).contains(&s));
            }
        }
    }
}
