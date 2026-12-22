// What the tray program and this window tell each other. crates/core/src/protocol.rs has the same types.

declare const kind: unique symbol;
/** A text or a number with a meaning, so that the compiler does not let two of them be mixed up. */
type Kind<Value, Name extends string> = Value & { readonly [kind]: Name };

export type ModelId = Kind<string, 'model'>;
export type ScreenId = Kind<string, 'screen'>;
export type ProfileId = Kind<string, 'profile'>;
export type ProgramName = Kind<string, 'program'>;
export type SettingId = Kind<string, 'setting'>;
export type Level = Kind<number, 'level'>;

/** The profile that is on while no game is visible. It is always there. */
export const DESKTOP = 'Desktop' as ProfileId;

export type Theme = 'system' | 'dark' | 'light';
export type Reason = 'no-game' | 'game' | 'picked' | 'showing' | 'paused';
export type Levels = Partial<Record<SettingId, Level>>;

export interface Graphics {
  on: boolean;
  /** Percent, 50 to 100. */
  vibrance: number;
  /** Degrees. */
  hue: number;
  /** Percent, 50 is neutral. */
  brightness: number;
  contrast: number;
  gamma: number;
}

export interface Look {
  mode?: Level;
  settings: Levels;
  graphics: Graphics;
}

export interface StartingLook extends Look {
  name: string;
  note: string;
}

export interface Profile {
  name: ProfileId;
  programs: ProgramName[];
  looks: Partial<Record<ModelId, Look>>;
}

export interface Mode {
  level: Level;
  name: string;
  locks: SettingId[];
  levels: Levels;
}

export interface SettingChoice {
  level: Level;
  name: string;
  gamma?: number;
  lift?: number;
  /** Settings that can't be changed while this choice is on, with the level that they then have. */
  holds?: Levels;
}

export type Setting = {
  id: SettingId;
  name: string;
  /** Another setting that must have a certain level first. */
  needs?: { setting: SettingId; level: Level };
} & ({ choices: SettingChoice[] } | { slider: { highest: Level; neutral?: Level } });

export interface Monitor {
  screen: ScreenId;
  model: ModelId;
  number: number;
  name: string;
  shortName: string;
  note: string;
  /** It has a description file. */
  full: boolean;
  answers: boolean;
  /** Milliseconds. */
  time: number | null;
  allowed: boolean;
  /** The profile that this monitor should show now. */
  profile: ProfileId;
  modes: Mode[];
  /** What a mode's levels are, for a monitor without modes. */
  levels: Levels;
  settings: Setting[];
  looks: StartingLook[];
  vibrance: boolean;
  hue: boolean;
  report: string | null;
}

export interface Program {
  title: string;
  program: ProgramName;
}

export type Problem =
  | { type: 'silent'; monitor: string }
  | { type: 'not-back'; monitor: string; profile: ProfileId }
  | { type: 'refused'; monitor: string; settings: string[] }
  | { type: 'hdr'; monitor: string }
  | { type: 'nvidia'; setting: string; level: number }
  | { type: 'broken-config'; kept: string }
  | { type: 'not-saved'; why: string };

/** Everything that the window shows. */
export interface State {
  version: string;
  welcomed: boolean;
  automatic: boolean;
  autostart: boolean;
  news: boolean;
  theme: Theme;
  /** The profile that is on, and why. */
  active: ProfileId;
  reason: Reason;
  /** The Desktop profile comes first. */
  profiles: [Profile, ...Profile[]];
  monitors: Monitor[];
  programs: Program[];
  problems: Problem[];
  /** Why the last game was not added. */
  error: string | null;
}

export type Command =
  | { type: 'ready' }
  | { type: 'pick'; profile: ProfileId }
  | { type: 'automatic'; on: boolean }
  | { type: 'show'; profile: ProfileId | null }
  | { type: 'mode'; profile: ProfileId; model: ModelId; level: Level }
  | { type: 'set'; profile: ProfileId; model: ModelId; setting: SettingId; level: Level | null }
  | { type: 'graphics'; profile: ProfileId; model: ModelId; graphics: Graphics }
  | { type: 'programs' }
  | { type: 'add'; name: string; program: string; look: string }
  | { type: 'remove'; profile: ProfileId }
  | { type: 'allow'; model: ModelId; on: boolean }
  | { type: 'look-again' }
  | { type: 'time'; screen: ScreenId }
  | { type: 'report'; screen: ScreenId }
  | { type: 'autostart'; on: boolean }
  | { type: 'news'; on: boolean }
  | { type: 'theme'; theme: Theme }
  | { type: 'welcomed' }
  | { type: 'open-window' }
  | { type: 'quit' };
