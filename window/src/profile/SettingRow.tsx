import { Button } from '../parts/Button';
import { Choice } from '../parts/Choice';
import { Slider } from '../parts/Slider';
import { useDraft } from '../parts/useDraft';
import type { Level } from '../protocol';
import type { ShownSetting } from '../view';
import css from './SettingRow.module.css';

interface Props {
  shown: ShownSetting;
  /** What to say about a setting that the profile leaves alone. */
  given: string;
  /** Null: the profile leaves the setting alone from now on. */
  onSet: (level: Level | null) => void;
}

export function SettingRow({ shown, given, onSet }: Props) {
  const { setting, level = null, own, fixed } = shown;
  const [draft, change] = useDraft(level, onSet);
  const value = fixed ? level : draft;
  return (
    <div className={css.row} data-fixed={fixed} data-own={own}>
      <span className={css.name}>{setting.name}</span>
      {'choices' in setting ? (
        <div className={css.control}>
          <Choice
            label={setting.name}
            options={setting.choices.map(({ level, name }) => ({ value: level, name }))}
            chosen={level ?? undefined}
            given={!own}
            disabled={fixed}
            onChoose={onSet}
          />
        </div>
      ) : (
        <div className={css.control}>
          <Slider
            label={setting.name}
            value={value}
            highest={setting.slider.highest}
            step={setting.slider.step}
            text={value === null ? 'Unknown' : `${value}`}
            lit={own}
            disabled={fixed}
            onChange={(value) => change(value as Level)}
          />
          <span className={css.value} aria-hidden="true">
            {value ?? '–'}
          </span>
        </div>
      )}
      <div className={css.side}>
        {own ? (
          <Button kind="text" aria-label={`Reset ${setting.name}`} onClick={() => change(null)}>
            Reset
          </Button>
        ) : (
          <span className={css.given}>{fixed ? 'Fixed' : given}</span>
        )}
      </div>
    </div>
  );
}
