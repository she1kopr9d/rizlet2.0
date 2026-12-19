import { Pagination } from '../../../components/ui';
import { usePermissions } from '../hooks/usePermissions';
import s from './Rbac.module.css';

export default function PermissionsPage() {
  const { data, loading, error, meta, setPage } = usePermissions();

  if (loading) return <p className={s.state}>Загрузка…</p>;
  if (error) return <p className={s.stateError}>{error}</p>;

  return (
    <section className={s.page}>
      <header className={s.header}>
        <h1>Права</h1>
        <p className={s.subtitle}>Справочник всех permissions в системе</p>
      </header>

      {data.length === 0 ? (
        <p className={s.state}>Права не найдены</p>
      ) : (
        <table className={s.table}>
          <thead>
            <tr>
              <th>ID</th>
              <th>Код</th>
              <th>Название</th>
            </tr>
          </thead>
          <tbody>
            {data.map((p) => (
              <tr key={p.id}>
                <td className={s.mono}>{p.id}</td>
                <td className={s.mono}>{p.code}</td>
                <td>{p.verbose_name}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {meta && meta.total > 0 && (
        <Pagination page={meta.page} pages={meta.total_pages} total={meta.total}
          perPage={meta.per_page} onChange={setPage} />
      )}
    </section>
  );
}
