import { describe, expect, it } from 'vitest'
import base from '../../vite.config'

/**
 * The dev server must be reachable at the address the instructions name.
 *
 * These are not style assertions. Left to itself Vite binds whatever
 * `localhost` resolves to first, which on Windows is the IPv6 loopback — the
 * server then answers on `http://[::1]:5173` and not on
 * `http://127.0.0.1:5173`. A browser tries the IPv4 address first, gets
 * nothing, and reports the site as unreachable while the terminal still says
 * "ready". That failure is silent, it looks exactly like a broken
 * application, and it cost a real afternoon. So the address is pinned, and
 * pinned here as well so unpinning it fails a test rather than a player.
 */
// `defineConfig` already gives this a `UserConfig` type; asserting one would
// be redundant, and eslint's type-aware pass says so.
const config = base

describe('the dev server', () => {
  it('binds the IPv4 loopback rather than trusting resolver order', () => {
    // Not `'localhost'`: that is the ambiguity, not a fix for it.
    expect(config.server?.host).toBe('127.0.0.1')
  })

  it('fails on a taken port instead of quietly moving to another one', () => {
    // Drifting to 5174 sends the player to a port no instruction names,
    // which is indistinguishable from the app being down.
    expect(config.server?.strictPort).toBe(true)
  })

  it('proxies the api by address, in the same direction', () => {
    // The server defaults to 127.0.0.1:8080, so a `localhost` target that
    // resolved to `::1` would find nothing listening there.
    const proxy = config.server?.proxy?.['/v1']
    const target = typeof proxy === 'string' ? proxy : proxy?.target
    expect(target).toBe('http://127.0.0.1:8080')
  })

  it('serves the port the readme and the dev script both name', () => {
    expect(config.server?.port).toBe(5173)
  })
})
