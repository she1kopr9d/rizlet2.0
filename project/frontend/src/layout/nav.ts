import { BookOpen, GraduationCap, RotateCcw, User } from 'lucide-react';

export const navItems = [
  { to: '/decks/mine', label: 'Мои словари', icon: BookOpen, end: false },
  { to: '/progress', label: 'Обучение', icon: GraduationCap, end: true },
  { to: '/review', label: 'Повторение', icon: RotateCcw, end: true },
  { to: '/profile', label: 'Профиль', icon: User, end: true },
];
