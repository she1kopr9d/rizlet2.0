import ProfilePage from './ProfilePage'

export default function PublicProfilePage({ username }: { username: string }) {
    return <ProfilePage key={username} username={username} />
}
