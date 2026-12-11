// The host's settings card, built from what the welcome said each game holds and the lobby's latest values
import type { ServerMessage } from './protocol'
import type { SettingsSectionView } from './ui'

type Of<T extends ServerMessage['type']> = Extract<ServerMessage, { type: T }>

// A section for each game that has settings. A value the lobby doesn't have yet shows the default
export function settingsSections(welcome: Of<'welcome'>, lobby: Of<'lobby'>): SettingsSectionView[] {
  return welcome.settings_info.map((game) => ({
    id: game.game,
    name: game.name,
    settings: game.settings.map((setting) => {
      const value = lobby.game_settings[game.game]?.[setting.id]
      const kind = setting.kind
      return kind.type === 'number'
        ? { id: setting.id, name: setting.name, kind: 'number', value: typeof value === 'number' ? value : kind.default, min: kind.min, max: kind.max }
        : { id: setting.id, name: setting.name, kind: 'choice', value: typeof value === 'string' ? value : kind.default, choices: kind.choices }
    }),
  }))
}
