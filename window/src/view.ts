// What a profile does on a monitor, as the pages show it.
import type {
  Graphics,
  Level,
  Levels,
  Look,
  Mode,
  Monitor,
  Profile,
  Setting,
  SettingChoice,
  SettingId,
  State,
} from './protocol';

export const NEUTRAL: Graphics = { on: false, vibrance: 50, hue: 0, brightness: 50, contrast: 50, gamma: 1 };

export interface ShownSetting {
  setting: Setting;
  /** Undefined: nobody has read it yet. */
  level: Level | undefined;
  /** The profile sets it itself. */
  own: boolean;
  /** The picture mode or another setting decides, so it can't be changed. */
  fixed: boolean;
}

export interface View {
  mode: Mode | undefined;
  settings: ShownSetting[];
  graphics: Graphics;
}

/** The monitor for what has room for only one: the first that profiles may change. */
export const mainMonitor = ({ monitors }: State) => monitors.find(({ allowed }) => allowed) ?? monitors[0];

/** The choice that a setting shows at this level. */
export const choiceAt = (setting: Setting, level: Level | undefined): SettingChoice | undefined =>
  'choices' in setting ? setting.choices.find((choice) => choice.level === level) : undefined;

export function viewOf({ profiles }: State, profile: Profile, monitor: Monitor | undefined): View {
  if (!monitor) return { mode: undefined, settings: [], graphics: NEUTRAL };
  // A monitor that has just been allowed has no look yet, and a look without a picture mode has the Desktop's.
  const look = profile.looks[monitor.model] ?? { settings: {}, graphics: NEUTRAL };
  return viewOfLook(monitor, { ...look, mode: look.mode ?? profiles[0].looks[monitor.model]?.mode });
}

export function viewOfLook(monitor: Monitor, look: Look): View {
  const mode = monitor.modes.find(({ level }) => level === look.mode);
  return { mode, settings: shownSettings(monitor, look.settings, mode), graphics: look.graphics };
}

function shownSettings(monitor: Monitor, own: Levels, mode: Mode | undefined): ShownSetting[] {
  const given = mode?.levels ?? monitor.levels;
  const isLocked = (id: SettingId) => mode?.locks.includes(id) ?? false;
  const free = (id: SettingId) => (isLocked(id) ? given[id] : (own[id] ?? given[id]));
  const held: Levels = Object.assign({}, ...monitor.settings.map((one) => choiceAt(one, free(one.id))?.holds));
  const shown = (id: SettingId) => held[id] ?? free(id);
  return monitor.settings
    .filter(({ needs }) => !needs || shown(needs.setting) === needs.level)
    .map((setting) => {
      const fixed = isLocked(setting.id) || setting.id in held;
      return { setting, level: shown(setting.id), own: !fixed && setting.id in own, fixed };
    });
}
