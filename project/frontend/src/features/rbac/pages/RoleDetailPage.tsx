import { useState } from 'react';
import { useParams } from 'react-router-dom';
import { Button } from '../../../components/ui';
import { useAllPermissions } from '../hooks/usePermissions';
import { useRole } from '../hooks/useRoles';
import s from './Rbac.module.css';

export default function RoleDetailPage() {
  const { id } = useParams();
  const roleId = Number(id);
  const roles = useRole(roleId);
  const permissions = useAllPermissions();

  const role = roles.data;

  const [draft, setDraft] = useState<{ id: number; name: string } | null>(null);
  const { busy, mutationError } = roles;

  if (!Number.isFinite(roleId)) return <p className={s.stateError}>Неверный id</p>;
  if (roles.loading || permissions.loading) return <p className={s.state}>Загрузка…</p>;
  if (roles.error || permissions.error) return <p className={s.stateError}>{roles.error || permissions.error}</p>;
  if (!role) return <p className={s.stateError}>Роль не найдена</p>;

  const name = draft?.id === roleId ? draft.name : role.verbose_name;

  const handleRename = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || name.trim() === role.verbose_name) return;
    if (await roles.rename({ verbose_name: name.trim() })) setDraft(null);
  };

  const available = (permissions.data ?? []).filter(
    (p) => !role.permissions.includes(p.code)
  );

  return (
    <section className={s.page}>
      <header className={s.header}>
        <h1>Роль «{role.verbose_name}»</h1>
        <p className={s.subtitle}>ID {role.id}</p>
      </header>

      {mutationError && <p role="alert" className={s.stateError}>{mutationError}</p>}
      <form className={s.inlineForm} onSubmit={handleRename}>
        <input
          className={s.input}
          value={name}
          onChange={(e) => setDraft({ id: roleId, name: e.target.value })}
          maxLength={100}
        />
        <Button type="submit" disabled={busy || !name.trim() || name.trim() === role.verbose_name}>
          Переименовать
        </Button>
      </form>

      <h2 className={s.sectionTitle}>Права роли</h2>
      {role.permissions.length === 0 ? (
        <p className={s.state}>Права не назначены</p>
      ) : (
        <ul className={s.chips}>
          {role.permissions.map((code) => (
            <li key={code} className={s.chip}>
              <span className={s.mono}>{code}</span>
              <button
                type="button"
                className={s.chipRemove}
                disabled={busy}
                onClick={() => roles.removePermission(code)}
                aria-label={`Убрать ${code}`}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
      )}

      <h2 className={s.sectionTitle}>Добавить права</h2>
      {available.length === 0 ? (
        <p className={s.state}>Все права уже назначены</p>
      ) : (
        <ul className={s.checkList}>
          {available.map((p) => (
            <li key={p.code} className={s.checkRow}>
              <span className={s.mono}>{p.code}</span>
              <span className={s.muted}>{p.verbose_name}</span>
              <Button
                variant="ghost"
                size="sm"
                disabled={busy}
                onClick={() => roles.addPermissions({ codes: [p.code] })}
              >
                Добавить
              </Button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
