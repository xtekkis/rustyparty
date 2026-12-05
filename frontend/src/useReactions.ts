// The reactions from the last 2 seconds, as the kit draws them
import { useEffect, useState } from 'react'
import { toPlayerView } from './players'
import type { Reaction } from './ui'
import type { Server } from './useServer'

// "It pops in, floats up about 260px and fades": 2 seconds
const SHOWN_FOR_MS = 2000

export function useReactions(server: Server): Reaction[] {
  const { reactions, lobby } = server.state
  const [now, setNow] = useState(Date.now)

  // Wake up when the oldest reaction on screen should go
  useEffect(() => {
    const shown = reactions.filter((reaction) => now - reaction.at < SHOWN_FOR_MS)
    if (shown.length === 0) return
    const next = Math.min(...shown.map((reaction) => reaction.at + SHOWN_FOR_MS))
    const timer = setTimeout(() => setNow(Date.now()), Math.max(0, next - Date.now()))
    return () => clearTimeout(timer)
  }, [reactions, now])

  if (!lobby) return []
  return reactions.flatMap((reaction) => {
    const player = lobby.players.find((candidate) => candidate.id === reaction.player)
    if (!player || now - reaction.at >= SHOWN_FOR_MS) return []
    return [{ id: String(reaction.number), kind: reaction.kind, player: toPlayerView(player, lobby.host) }]
  })
}