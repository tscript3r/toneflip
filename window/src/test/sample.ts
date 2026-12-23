import type { Level, Look, ModelId, Monitor, Profile, ProfileId, SettingId, State } from '../protocol';
import json from './state.json';

/** A type as JSON has it: texts, numbers and lists without a special meaning. */
type Plain<Value> = Value extends string
  ? string
  : Value extends number
    ? number
    : Value extends boolean | null | undefined
      ? Value
      : Value extends (infer One)[]
        ? Plain<One>[]
        : { [Key in keyof Value]: Plain<Value[Key]> };

/** Does not compile any more when the tray program's state and protocol.ts drift apart. */
const plain: Plain<State> = json;

/**
 * The state that the Rust tests made, with other values where a test needs them. `news` is off, so that no test asks
 * GitHub.
 */
export const sample = (changes: Partial<State> = {}): State => ({
  ...(structuredClone(plain) as unknown as State),
  news: false,
  ...changes,
});

export const TARKOV = 'Escape from Tarkov' as ProfileId;
export const RACING = 'Counter-Strike 2' as ProfileId;

/** The monitors of the sample: the ASUS has picture modes and may be changed, the Lenovo has none and may not. */
export const monitorsOf = ({ monitors }: State) => monitors as [asus: Monitor, lenovo: Monitor];

export const profileOf = ({ profiles }: State, name: ProfileId) =>
  profiles.find((profile) => profile.name === name) as Profile;

export const lookOf = (state: State, name: ProfileId, { model }: Monitor) =>
  profileOf(state, name).looks[model] as Look;

export const id = (setting: string) => setting as SettingId;
export const level = (value: number) => value as Level;
export const model = (name: string) => name as ModelId;
