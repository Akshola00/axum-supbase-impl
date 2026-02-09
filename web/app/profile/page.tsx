"use client"	

import { useEffect, useState } from 'react'
import { useAuth } from '@/context/AuthContext'
import { useRouter } from 'next/navigation'

interface Profile {
  id: string
  email: string
  name: string | null
}

export default function Profile() {
  const { user, session, signOut } = useAuth()
  const [profile, setProfile] = useState<Profile | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const router = useRouter()

  useEffect(() => {
    if (!user) {
      router.push('/login')
      return
    }

    const fetchProfile = async () => {
      try {
        const response = await fetch('http://localhost:8080/profile/current', {
          headers: {
            'Authorization': `Bearer ${session?.access_token}`,
          },
        })

        if (!response.ok) {
          if (response.status === 401) {
            throw new Error('Unauthorized')
          }
          throw new Error('Failed to fetch profile')
        }

        const data = await response.json()
        setProfile(data)
      } catch (err: any) {
        setError(err.message)
      } finally {
        setLoading(false)
      }
    }

    fetchProfile()
  }, [user, session, router])

  if (!user) return null

  return (
    <div className="flex min-h-screen flex-col bg-zinc-50 dark:bg-black font-sans">
      <nav className="border-b border-zinc-200 dark:border-zinc-800 bg-white dark:bg-black px-6 py-4">
        <div className="mx-auto flex max-w-5xl items-center justify-between">
          <h1 className="text-xl font-bold text-black dark:text-zinc-50">App Logo</h1>
          <button
            onClick={signOut}
            className="rounded-full bg-zinc-100 dark:bg-zinc-800 px-4 py-2 text-sm font-medium text-zinc-900 dark:text-zinc-50 hover:bg-zinc-200 dark:hover:bg-zinc-700 transition-colors"
          >
            Sign Out
          </button>
        </div>
      </nav>

      <main className="mx-auto mt-16 w-full max-w-2xl px-6">
        <div className="overflow-hidden rounded-2xl border border-zinc-200 dark:border-zinc-800 bg-white dark:bg-zinc-900 shadow-sm">
          <div className="bg-zinc-900 dark:bg-zinc-800 p-8 text-white">
            <h2 className="text-2xl font-bold">User Profile</h2>
            <p className="mt-1 text-zinc-400">Authenticated with Supabase</p>
          </div>
          
          <div className="p-8 space-y-6">
            {loading ? (
              <div className="flex flex-col gap-4 animate-pulse">
                <div className="h-4 w-1/4 bg-zinc-200 dark:bg-zinc-800 rounded"></div>
                <div className="h-8 w-3/4 bg-zinc-100 dark:bg-zinc-800 rounded"></div>
              </div>
            ) : error ? (
              <div className="rounded-xl bg-red-50 dark:bg-red-900/20 p-4 text-red-600 dark:text-red-400">
                {error}
              </div>
            ) : profile ? (
              <>
                <div className="grid grid-cols-1 gap-6 sm:grid-cols-2">
                  <div>
                    <p className="text-xs font-semibold uppercase tracking-wider text-zinc-500">Full Name</p>
                    <p className="mt-1 text-lg font-medium text-black dark:text-white">{profile.name || 'Not provided'}</p>
                  </div>
                  <div>
                    <p className="text-xs font-semibold uppercase tracking-wider text-zinc-500">Email Address</p>
                    <p className="mt-1 text-lg font-medium text-black dark:text-white">{profile.email}</p>
                  </div>
                </div>
                <div className="pt-6 border-t border-zinc-100 dark:border-zinc-800">
                  <p className="text-xs font-semibold uppercase tracking-wider text-zinc-500">User ID</p>
                  <p className="mt-1 font-mono text-sm text-zinc-600 dark:text-zinc-400">{profile.id}</p>
                </div>
              </>
            ) : null}
          </div>
        </div>
      </main>
    </div>
  )
}
