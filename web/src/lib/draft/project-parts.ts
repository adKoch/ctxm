// What the project page asks about a project's parts: whether it is layered (several templates or an own part) and
// whether it has a draft to show.

import { type ApiClient, ApiError } from "../api/client";
import type { ProjectStatus } from "../api/types";

/** A project with one template and no own file reads as before several templates (0.6). */
export function isLayered(status: ProjectStatus): boolean {
  return status.templates.length > 1 || status.files.some((file) => file.own);
}

/**
 * Whether the draft screen has something to show: any answer but `no-draft`, so a draft that does not read or plan
 * still opens its screen, which says why.
 */
export async function hasDraft(api: ApiClient, project: string): Promise<boolean> {
  try {
    await api.getDraftPreview(project);
    return true;
  } catch (error) {
    return !isNoDraft(error);
  }
}

export function isNoDraft(error: unknown): boolean {
  return error instanceof ApiError && error.word === "no-draft";
}
