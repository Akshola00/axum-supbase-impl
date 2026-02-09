'use client'

import { useEffect, useState } from 'react'
import { useAuth } from '@/context/AuthContext'
import Link from 'next/link'

export default function Home() {
  const { user } = useAuth()
  const [healthStatus, setHealthStatus] = useState<string>('Checking...')
  const [healthOk, setHealthOk] = useState<boolean | null>(null)

  useEffect(() => {
    const checkHealth = async () => {
      try {
        const response = await fetch('http://localhost:8080/health')
        if (response.ok) {
          const data = await response.text()
          setHealthStatus(data || 'Healthy')
          setHealthOk(true)
        } else {
          setHealthStatus('Unhealthy')
          setHealthOk(false)
        }
      } catch (err) {
        setHealthStatus('Backend Offline')
        setHealthOk(false)
      }
    }

    checkHealth()
  }, [])

  return (
    <div className="flex min-h-screen flex-col items-center justify-center bg-zinc-50 dark:bg-black p-6 font-sans">
      <main className="w-full max-w-2xl text-center space-y-12">
        <div className="space-y-4">
          <h1 className="text-5xl font-extrabold tracking-tight text-black dark:text-white sm:text-6xl">
            Supabase <span className="text-zinc-500">x</span> Axum
          </h1>
          <p className="text-lg text-zinc-600 dark:text-zinc-400">
            A seamless authentication bridge between your frontend and Rust backend.
          </p>
        </div>

        <div className="inline-flex items-center gap-2 rounded-full border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-4 py-2 text-sm font-medium">
          <span className={`h-2 w-2 rounded-full ${healthOk === true ? 'bg-green-500' : healthOk === false ? 'bg-red-500' : 'bg-zinc-300 animate-pulse'}`}></span>
          <span className="text-zinc-600 dark:text-zinc-400">Backend Status:</span>
          <span className="text-zinc-900 dark:text-zinc-50">{healthStatus}</span>
        </div>

        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          {user ? (
            <Link
              href="/profile"
              className="flex h-14 items-center justify-center rounded-2xl bg-zinc-900 dark:bg-zinc-50 px-8 text-base font-semibold text-white dark:text-zinc-900 shadow-lg transition-transform hover:scale-[1.02]"
            >
              Go to Profile
            </Link>
          ) : (
            <>
              <Link
                href="/login"
                className="flex h-14 items-center justify-center rounded-2xl bg-zinc-900 dark:bg-zinc-50 px-8 text-base font-semibold text-white dark:text-zinc-900 shadow-lg transition-transform hover:scale-[1.02]"
              >
                Log In
              </Link>
              <Link
                href="/signup"
                className="flex h-14 items-center justify-center rounded-2xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 px-8 text-base font-semibold text-zinc-900 dark:text-zinc-50 transition-all hover:bg-zinc-50 dark:hover:bg-zinc-800"
              >
                Sign Up
              </Link>
            </>
          )}
        </div>

        <div className="pt-8 text-sm text-zinc-500 dark:text-zinc-500">
          Backend running on <code className="rounded bg-zinc-100 dark:bg-zinc-900 px-1 py-0.5">localhost:8080</code>
        </div>
      </main>
    </div>
  )
}
