// A short beat after a vote: which game or deck won, or that nobody voted
import { gameOptions } from './games'
import { VoteResultScreen } from './ui'
import type { Server } from './useServer'

interface VoteResultProps {
  server: Server
}

export function VoteResult({ server }: VoteResultProps) {
  const { voteEnd, lobby } = server.state
  const result = voteEnd?.result
  const winner =
    result && voteEnd.vote && lobby
      ? gameOptions(voteEnd.vote, lobby).find((option) => option.id === (result.deck ?? result.game))
      : undefined
  // No game shows "Nobody voted. Back to the lobby."
  return <VoteResultScreen game={winner} tie={result?.tie_break} variant={result?.deck ? 'deck' : 'game'} />
}
