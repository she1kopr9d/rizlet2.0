import { Alert, EmptyState, Loader, Pagination, Table, Td, Th, Tr } from '../../../components/ui'
import { usePermissions } from '../../../hooks/rbac/usePermissions'
import s from './Rbac.module.css'

export default function PermissionsPage() {
    const { data, loading, error, meta, setPage } = usePermissions()

    if (loading)
        return (
            <div className={s.loading} role="status">
                <Loader />
                Загрузка…
            </div>
        )
    if (error) return <Alert tone="danger">{error}</Alert>

    return (
        <section className={s.page}>
            <header className={s.header}>
                <h2>Права</h2>
                <p className={s.subtitle}>Справочник всех permissions в системе</p>
            </header>

            {data.length === 0 ? (
                <EmptyState compact title="Права не найдены" />
            ) : (
                <Table>
                    <thead>
                        <Tr>
                            <Th scope="col">ID</Th>
                            <Th scope="col">Код</Th>
                            <Th scope="col">Название</Th>
                        </Tr>
                    </thead>
                    <tbody>
                        {data.map((p) => (
                            <Tr key={p.id}>
                                <Td className={s.mono}>{p.id}</Td>
                                <Td className={s.mono}>{p.code}</Td>
                                <Td>{p.verbose_name}</Td>
                            </Tr>
                        ))}
                    </tbody>
                </Table>
            )}
            {meta && meta.total > 0 && (
                <Pagination
                    page={meta.page}
                    pages={meta.total_pages}
                    total={meta.total}
                    perPage={meta.per_page}
                    onChange={setPage}
                />
            )}
        </section>
    )
}
