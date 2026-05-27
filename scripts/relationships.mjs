/**
 * Lore-accurate champion relationships for The Rift seed.
 * Keys and values are DDragon champion IDs.
 * All relationships are stored bidirectionally in the seed script.
 */
export const RELATIONSHIPS = {
  // ── Romantic / Bonded ──────────────────────────
  Xayah:         ['Rakan'],
  Rakan:         ['Xayah'],
  Ashe:          ['Tryndamere', 'Braum'],
  Tryndamere:    ['Ashe'],
  Lucian:        ['Senna'],
  Senna:         ['Lucian'],

  // ── Siblings ───────────────────────────────────
  Yasuo:         ['Yone', 'Taliyah'],
  Yone:          ['Yasuo'],
  Garen:         ['Lux'],
  Lux:           ['Garen', 'Ezreal'],
  Darius:        ['Draven'],
  Draven:        ['Darius'],
  Katarina:      ['Cassiopeia'],
  Cassiopeia:    ['Katarina'],
  Nasus:         ['Renekton'],
  Renekton:      ['Nasus'],
  Morgana:       ['Kayle'],
  Kayle:         ['Morgana'],

  // ── Kinkou / Ionian Order ──────────────────────
  Shen:          ['Kennen', 'Akali'],
  Kennen:        ['Shen', 'Akali'],
  Akali:         ['Shen', 'Kennen'],
  Zed:           ['Kayn'],          // master-student (rivals with Shen)
  Kayn:          ['Zed'],

  // ── Piltover / Zaun ────────────────────────────
  Caitlyn:       ['Vi', 'Jayce'],
  Vi:            ['Caitlyn', 'Jinx'],
  Jinx:          ['Vi', 'Ekko'],
  Ekko:          ['Jinx'],
  Jayce:         ['Caitlyn', 'Heimerdinger', 'Viktor'],
  Heimerdinger:  ['Jayce'],
  Viktor:        ['Jayce'],
  Zeri:          ['Ekko'],

  // ── Demacia ────────────────────────────────────
  JarvanIV:      ['Garen', 'Shyvana', 'XinZhao'],
  Shyvana:       ['JarvanIV'],
  XinZhao:       ['JarvanIV'],
  Poppy:         ['Lulu', 'Garen'],
  Lulu:          ['Poppy'],
  Galio:         ['Lux', 'Garen'],

  // ── Targon ─────────────────────────────────────
  Leona:         ['Diana', 'Taric', 'Pantheon'],
  Diana:         ['Leona'],
  Taric:         ['Leona', 'Ezreal'],
  Ezreal:        ['Taric', 'Lux'],
  Pantheon:      ['Leona'],

  // ── Freljord ───────────────────────────────────
  Braum:         ['Ashe', 'Sejuani', 'Nunu'],
  Sejuani:       ['Braum', 'Olaf'],
  Olaf:          ['Sejuani'],
  Nunu:          ['Braum', 'Amumu'],
  Lissandra:     ['Sejuani'],

  // ── Bilgewater ─────────────────────────────────
  Graves:        ['TwistedFate', 'MissFortune'],
  TwistedFate:   ['Graves'],
  MissFortune:   ['Graves', 'Pyke', 'Kalista'],
  Gangplank:     ['Illaoi'],
  Illaoi:        ['Gangplank'],
  Pyke:          ['MissFortune'],
  Kalista:       ['MissFortune'],
  Nautilus:      ['TwistedFate'],   // shared Butcher's Bridge history

  // ── Shadow Isles ───────────────────────────────
  Thresh:        ['Hecarim'],
  Hecarim:       ['Thresh'],
  Maokai:        ['Yorick'],        // both reluctant undead
  Yorick:        ['Maokai'],

  // ── Noxus ──────────────────────────────────────
  Swain:         ['Leblanc', 'Darius'],
  Leblanc:       ['Swain'],

  // ── Shurima ────────────────────────────────────
  Azir:          ['Sivir'],
  Sivir:         ['Azir'],
  Nasus:         ['Renekton'],      // already above; included for clarity

  // ── Void ───────────────────────────────────────
  Malzahar:      ['Kassadin'],      // Kassadin hunts Malzahar (rivals, connected)
  Kassadin:      ['Malzahar'],

  // ── Cosmic / Celestial ─────────────────────────
  AurelionSol:   ['Zoe'],
  Zoe:           ['AurelionSol'],
  Soraka:        ['Sona'],
  Sona:          ['Soraka'],

  // ── Lonely ones find each other ────────────────
  Amumu:         ['Nunu'],

  // ── Misc close allies ──────────────────────────
  Taliyah:       ['Yasuo'],
  Tahmkench:     ['Nautilus'],      // Bilgewater sharks
  DrMundo:       ['Singed'],        // Zaun mad scientists
  Singed:        ['DrMundo'],
};
