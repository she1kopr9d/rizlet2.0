import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Button, Pagination } from '../../../components/ui';
import { useRoles } from '../hooks/useRoles';
import s from './Rbac.module.css';

export default function RolesPage() {
  const { data, loading, error, meta, setPage, create, remove, busy, mutationError } = useRoles();
  const [name, setName] = useState('');

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    if (await create({ verbose_name: name.trim() })) setName('');
  };

  const handleDelete = async (id: number, label: string) => {
    if (!confirm(`Удалить роль «${label}»?`)) return;
    await remove(id);
  };

  if (loading) return <p className={s.state}>Загрузка…</p>;
  if (error) return <p className={s.stateError}>{error}</p>;

  return (
    <section className={s.page}>
      <header className={s.header}>
        <h1>Роли</h1>
        <p className={s.subtitle}>Создание, переименование и удаление ролей</p>
      </header>

      <form className={s.inlineForm} onSubmit={handleCreate}>
        <input
          className={s.input}
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Название новой роли"
          maxLength={100}
        />
        <Button type="submit" disabled={busy || !name.trim()}>
          Создать
        </Button>
      </form>

      {mutationError && <p role="alert" className={s.stateError}>{mutationError}</p>}
      {data.length === 0 && <p className={s.state}>Ролей пока нет</p>}
      <table className={s.table}>
        <thead>
          <tr>
            <th>ID</th>
            <th>Название</th>
            <th>Права</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {data.map((role) => (
            <tr key={role.id}>
              <td className={s.mono}>{role.id}</td>
              <td>
                <Link to={`/rbac/roles/${role.id}`} className={s.link}>
                  {role.verbose_name}
                </Link>
              </td>
              <td className={s.mono}>{role.permissions.length}</td>
              <td className={s.actions}>
                <Link to={`/rbac/roles/${role.id}`}>
                  <Button variant="ghost" size="sm">Открыть</Button>
                </Link>
                <Button
                  variant="ghost"
                  size="sm"
                  disabled={busy}
                  onClick={() => handleDelete(role.id, role.verbose_name)}
                >
                  Удалить
                </Button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {meta && meta.total > 0 && (
        <Pagination page={meta.page} pages={meta.total_pages} total={meta.total}
          perPage={meta.per_page} onChange={setPage} />
      )}
    </section>
  );
}
