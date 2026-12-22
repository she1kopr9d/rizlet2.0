import { Alert, Button, Loader } from '../../components/ui'

export function DeckLoading({ error, reload }: { error?: string; reload: () => void }) {
    return error ? (
        <Alert
            tone="danger"
            title="Не удалось загрузить данные"
            action={<Button onClick={reload}>Повторить</Button>}
        >
            {error}
        </Alert>
    ) : (
        <Loader />
    )
}
