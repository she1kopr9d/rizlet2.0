import { useState } from 'react';
import { useParams } from 'react-router-dom';
import { Button } from '../../../components/ui';
import { useUserRoles } from '../hooks/useUserRoles';
import { useAllRoles } from '../hooks/useRoles';
import s from './Rbac.module.css';

export default function UserRolesPage() {
  const { id } = useParams();
  const userId = Number(id);
  const { data, loading, error, assign, unassign, busy, mutationError } = useUserRoles(userId);
  const roles = useAllRoles();
  const [selected, setSelected] = useState<number | ''>('');

  if (!Number.isFinite(userId)) return <p className={s.stateError}>Неверный id</p>;
  if (loading || roles.loading) return <p className={s.state}>Загрузка…</p>;
  if (error || roles.error) return <p className={s.stateError}>{error || roles.error}</p>;
  if (!data) return null;

  const assignedIds = new Set(data.roles.map((r) => r.id));
  const available = (roles.data ?? []).filter((r) => !assignedIds.has(r.id));

  const handleAssign = async () => {
    if (selected === '') return;
    if (await assign({ role_id: selected })) setSelected('');
  };

  return (
    <section className={s.page}>
      <header className={s.header}>
        <h1>Роли пользователя #{data.user_id}</h1>
        <p className={s.subtitle}>Назначение и снятие ролей</p>
      </header>

      {mutationError && <p role="alert" className={s.stateError}>{mutationError}</p>}
      {data.roles.length === 0 ? (
        <p className={s.state}>Ролей нет</p>
      ) : (
        <table className={s.table}>
          <thead>
            <tr>
              <th>ID</th>
              <th>Название</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {data.roles.map((role) => (
              <tr key={role.id}>
                <td className={s.mono}>{role.id}</td>
                <td>{role.verbose_name}</td>
                <td className={s.actions}>
                  <Button variant="ghost" size="sm" disabled={busy} onClick={() => unassign(role.id)}>
                    Снять
                  </Button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      <h2 className={s.sectionTitle}>Назначить роль</h2>
      <div className={s.inlineForm}>
        <select
          className={s.input}
          value={selected}
          onChange={(e) => setSelected(e.target.value === '' ? '' : Number(e.target.value))}
        >
          <option value="">— выберите роль —</option>
          {available.map((r) => (
            <option key={r.id} value={r.id}>{r.verbose_name}</option>
          ))}
        </select>
        <Button type="button" disabled={busy || selected === ''} onClick={handleAssign}>
          Назначить
        </Button>
      </div>
    </section>
  );
}
