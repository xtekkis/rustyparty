// Everyone picks a game, then its deck if it has more than one. Each vote ends when everyone has
// voted, or when time runs out
import { gameOptions } from './games'
import { GameVoteScreen } from './ui'
import { useCountdown } from './useCountdown'
import type { Server } from './useServer'

interface VoteProps {
  server: Server
}

export function Vote({ server }: VoteProps) {
  const { welcome, lobby, vote, voteAt } = server.state
  const seconds = useCountdown(vote?.ends_in, voteAt)
  if (!welcome || !lobby || !vote) return null

  const pickingDeck = vote.deck_for !== null
  const myVote = Object.keys(vote.votes).find((choice) => vote.votes[choice].includes(welcome.player_id))
  const votedCount = Object.values(vote.votes).reduce((count, voters) => count + voters.length, 0)
  // Like the server, only players who are connected need to vote
  const playerCount = lobby.players.filter((player) => player.connected).length

  return (
    <GameVoteScreen
      title={pickingDeck ? 'Pick a deck' : 'Pick a game'}
      variant={pickingDeck ? 'deck' : 'game'}
      games={gameOptions(vote, lobby)}
      myVote={myVote}
      seconds={seconds}
      votedCount={votedCount}
      playerCount={playerCount}
      onVote={(choice) =>
        server.send(pickingDeck ? { type: 'vote_deck', deck: choice } : { type: 'vote', game: choice })
      }
    />
  )
}
