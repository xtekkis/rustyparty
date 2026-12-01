// This phone's seat was opened in another tab or on another phone, which now has it
import { MessageScreen } from './ui'
import type { Server } from './useServer'

interface ReplacedProps {
  server: Server
  onHome: () => void
}

export function Replaced({ server, onHome }: ReplacedProps) {
  return (
    <MessageScreen
      title="This room is open somewhere else"
      body="You opened it in another tab or on another phone."
      action={{ label: 'Play here', onClick: server.takeBack }}
      secondary={{ label: 'Back to home', onClick: onHome }}
    />
  )
}