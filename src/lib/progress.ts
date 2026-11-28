import { useSyncExternalStore } from "react";

const STORAGE_KEY = "forja:progress:v1";

export type ProgressState = {
  completed: Record<string, boolean>;
  last?: { courseSlug: string; lessonSlug: string };
};

const EMPTY: ProgressState = { completed: {} };

function hasStorage(): boolean {
  return typeof localStorage !== "undefined";
}

function read(): ProgressState {
  if (!hasStorage()) return EMPTY;
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return EMPTY;
    const parsed = JSON.parse(raw) as Partial<ProgressState> | null;
    if (!parsed || typeof parsed !== "object") return EMPTY;
    return {
      completed: parsed.completed && typeof parsed.completed === "object" ? parsed.completed : {},
      last: parsed.last,
    };
  } catch {
    return EMPTY;
  }
}

let state = read();
const listeners = new Set<() => void>();

function commit(next: ProgressState) {
  state = next;
  if (hasStorage()) {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch {
      // storage full or blocked: keep the in-memory state
    }
  }
  listeners.forEach((listener) => listener());
}

export function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function getSnapshot(): ProgressState {
  return state;
}

export function useProgress(): ProgressState {
  return useSyncExternalStore(subscribe, getSnapshot, () => EMPTY);
}

export function lessonKey(courseSlug: string, lessonSlug: string): string {
  return `${courseSlug}/${lessonSlug}`;
}

export function isLessonComplete(
  progress: ProgressState,
  courseSlug: string,
  lessonSlug: string,
): boolean {
  return progress.completed[lessonKey(courseSlug, lessonSlug)] === true;
}

export function toggleLessonComplete(courseSlug: string, lessonSlug: string): void {
  const key = lessonKey(courseSlug, lessonSlug);
  const completed = { ...state.completed };
  if (completed[key]) {
    delete completed[key];
  } else {
    completed[key] = true;
  }
  commit({ ...state, completed, last: { courseSlug, lessonSlug } });
}

export function markLessonComplete(courseSlug: string, lessonSlug: string): void {
  const key = lessonKey(courseSlug, lessonSlug);
  if (state.completed[key]) return;
  commit({
    ...state,
    completed: { ...state.completed, [key]: true },
    last: { courseSlug, lessonSlug },
  });
}

export function setLastVisited(courseSlug: string, lessonSlug: string): void {
  if (state.last?.courseSlug === courseSlug && state.last?.lessonSlug === lessonSlug) {
    return;
  }
  commit({ ...state, last: { courseSlug, lessonSlug } });
}

export function countCompleted(
  progress: ProgressState,
  courseSlug: string,
  lessonSlugs: string[],
): number {
  return lessonSlugs.filter((slug) => isLessonComplete(progress, courseSlug, slug)).length;
}
