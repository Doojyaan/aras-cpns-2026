export interface UserProfile {
  id: string;
  email: string;
  nickname: string;
  education_level: string;
  exact_major_name: string;
  need_category: string;
  target_agency_codes: string[];
  preferred_locations: string[];
  target_exam_date: string | null;
  accessibility_extra_time: boolean;
}

export interface MajorMatchEvaluation {
  status: "Tercantum" | "Padanan resmi" | "Perlu konfirmasi" | "Tidak tercantum" | string;
  reason: string;
  evidence_source_id: string | null;
}

export interface FormationItem {
  id: string;
  fiscal_year: number;
  agency_code: string;
  agency_name: string;
  job_title: string;
  formation_code: string;
  education_level: string;
  raw_qualifications: string[];
  match_s1_informatika: string;
  match_s1_teknik_informatika: string;
  profile_match: MajorMatchEvaluation;
  need_category: string;
  quota_total: number;
  quota_umum: number | null;
  quota_cumlaude: number | null;
  quota_disabilitas: number | null;
  quota_papua: number | null;
  placement_unit: string;
  placement_location: string;
  registration_open_date: string;
  registration_close_date: string;
  registration_close_time_wib: string | null;
  registration_close_label: string;
  days_remaining: number;
  min_gpa: number | null;
  accreditation_req: string;
  english_req: string;
  skb_format: string;
  special_requirements: string;
  source_id: string;
  source_url: string;
  source_ref: string;
  verification_status: string;
  checked_at: string;
  is_shortlisted: boolean;
  personal_notes: string;
}

export interface FormationsResponse {
  checked_at_wib: string;
  today_wib: string;
  evaluated_for_major: string;
  evaluated_for_level: string;
  total: number;
  agencies: { code: string; name: string }[];
  items: FormationItem[];
}

export interface ScheduleEventItem {
  event_id: string;
  fiscal_year: number;
  calendar_year_label: string;
  agency_code: string | null;
  stage_name: string;
  start_date: string;
  end_date: string;
  date_range_label: string;
  close_time_wib: string | null;
  close_label: string;
  time_precision: string;
  days_until_end: number;
  days_until_start: number;
  phase_state: "selesai" | "berjalan" | "akan_datang" | string;
  source_id: string;
  source_url: string;
  status: string;
  notes: string;
  checked_at: string;
}

export interface ChecklistItem {
  item_key: string;
  label: string;
  category: string;
  is_checked: boolean;
  updated_at: string;
}

export interface SourceItem {
  source_id: string;
  url: string;
  portal_url: string | null;
  issuer: string;
  doc_number: string;
  title: string;
  published_date: string | null;
  checked_at: string;
  scope: string;
  reference_pages: string;
  status: string;
  version: string;
  notes: string | null;
}

export interface DashboardData {
  today_wib: string;
  nearest_registration_deadline: ScheduleEventItem | null;
  nearest_skd_event: ScheduleEventItem | null;
  shortlist_count: number;
  shortlisted_formations: FormationItem[];
  checklist_completed: number;
  checklist_total: number;
  verified_formations_count: number;
  verified_sources_count: number;
  skd_ruleset_summary: {
    code?: string;
    name?: string;
    duration_minutes?: number;
    accessibility_duration_minutes?: number;
  };
  skb_syllabus_status: string;
}

export interface SkdTopicSummary {
  section: string;
  topic: string;
  count: number;
}

export interface SkdPackageSummary {
  package_id: string;
  title: string;
  exam_kind: "skd_cat" | "skb_cat" | string;
  content_label: string;
  linked_roles: string[];
  ruleset_code: string;
  question_count: number;
  section_counts: Record<string, number>;
  diagnostic_count: number;
  duration_minutes: number;
  accessibility_duration_minutes: number;
  topics: SkdTopicSummary[];
}

export interface ActiveOption {
  key: string;
  text: string;
}

export interface ActiveAttemptItem {
  position: number;
  question_id: string;
  section: string;
  topic: string;
  stem: string;
  figure_svg: string | null;
  options: ActiveOption[];
  selected_key: string | null;
  flagged: boolean;
  answer_version: number;
}

export interface AttemptState {
  id: string;
  package_id: string;
  mode: "simulasi" | "diagnosis" | "latihan" | string;
  section: string | null;
  topic: string | null;
  status: "active" | "finished" | string;
  started_at: string;
  deadline_at: string;
  server_now: string;
  duration_seconds: number;
  items: ActiveAttemptItem[];
}

export interface AttemptSummary {
  id: string;
  package_id: string;
  mode: string;
  section: string | null;
  topic: string | null;
  status: string;
  started_at: string;
  deadline_at: string;
  finished_at: string | null;
  question_count: number;
  answered_count: number;
  total_score: number | null;
  max_total: number | null;
  passed_all: boolean | null;
}

export interface SaveAnswerResponse {
  position: number;
  selected_key: string | null;
  flagged: boolean;
  answer_version: number;
  saved_at: string;
}

export interface SectionScore {
  section: string;
  score: number;
  max: number;
  threshold: number | null;
  passed: boolean | null;
  correct: number;
  answered: number;
  total: number;
}

export interface TopicScore {
  section: string;
  topic: string;
  earned: number;
  max: number;
  count: number;
}

export interface ReviewOption {
  key: string;
  text: string;
  weight: number;
}

export interface ReviewItem {
  position: number;
  question_id: string;
  section: string;
  topic: string;
  stem: string;
  figure_svg: string | null;
  options: ReviewOption[];
  selected_key: string | null;
  correct_key: string;
  earned: number;
  max: number;
  flagged: boolean;
  explanation: string;
}

export interface AttemptResult {
  attempt_id: string;
  package_id: string;
  mode: string;
  section: string | null;
  topic: string | null;
  ruleset_code: string;
  finish_reason: string;
  started_at: string;
  finished_at: string;
  duration_used_seconds: number;
  thresholds_applicable: boolean;
  need_category: string;
  sections: SectionScore[];
  total_score: number;
  max_total: number;
  passed_all: boolean | null;
  topics: TopicScore[];
  review: ReviewItem[];
}

export interface BookmarkItem {
  question_id: string;
  package_id: string;
  section: string;
  topic: string;
  stem: string;
  note: string;
  created_at: string;
}

export interface StudyPlan {
  weekly_target_sessions: number;
  weekly_target_questions: number;
  focus_topics: string[];
  notes: string;
  updated_at: string;
}

export interface WeeklyProgress {
  sessions_completed_7d: number;
  questions_answered_7d: number;
  latest_skd_score: number | null;
  latest_skb_score: number | null;
  shortlist_count: number;
}

export interface PartnerSummary {
  nickname: string;
  exact_major_name: string;
  sessions_completed_7d: number;
  questions_answered_7d: number;
  weekly_target_sessions: number;
  weekly_target_questions: number;
  latest_skd_score: number | null;
  shortlist_count: number;
}

export interface PlanningOverview {
  study_plan: StudyPlan;
  weekly_progress: WeeklyProgress;
  my_share_consent: boolean;
  partner_mutual_enabled: boolean;
  partner_summary: PartnerSummary | null;
}

export class ApiClientError extends Error {
  status: number;
  code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    credentials: "include",
    headers: {
      "Content-Type": "application/json",
      ...(init?.headers ?? {}),
    },
    ...init,
  });

  if (!res.ok) {
    let code = "HTTP_ERROR";
    let message = `Permintaan gagal (${res.status}).`;
    try {
      const body = await res.json();
      if (body?.error?.code) code = body.error.code;
      if (body?.error?.message) message = body.error.message;
    } catch {
      // ignore non-json body
    }
    throw new ApiClientError(res.status, code, message);
  }

  return res.json() as Promise<T>;
}

export const api = {
  me: () => request<{ user: UserProfile }>("/api/auth/me"),
  login: (email: string, password: string) =>
    request<{ user: UserProfile }>("/api/auth/login", {
      method: "POST",
      body: JSON.stringify({ email, password }),
    }),
  registrationStatus: () =>
    request<{ open_slots: string[]; registration_open: boolean }>(
      "/api/auth/registration-status",
    ),
  registerPrivate: (payload: {
    slot: "adit" | "debby";
    invite_code: string;
    email: string;
    password: string;
    nickname?: string;
    exact_major_name?: string;
  }) =>
    request<{ user: UserProfile }>("/api/auth/register", {
      method: "POST",
      body: JSON.stringify(payload),
    }),
  logout: () =>
    request<{ ok: boolean }>("/api/auth/logout", {
      method: "POST",
    }),
  updateProfile: (payload: Partial<UserProfile>) =>
    request<{ user: UserProfile }>("/api/auth/profile", {
      method: "PATCH",
      body: JSON.stringify(payload),
    }),
  dashboard: () => request<DashboardData>("/api/dashboard"),
  formations: (params: Record<string, string>) => {
    const qs = new URLSearchParams();
    for (const [k, v] of Object.entries(params)) {
      if (v && v !== "ALL") qs.set(k, v);
    }
    const suffix = qs.toString() ? `?${qs.toString()}` : "";
    return request<FormationsResponse>(`/api/formations${suffix}`);
  },
  sources: () => request<SourceItem[]>("/api/sources"),
  schedules: () => request<ScheduleEventItem[]>("/api/schedules"),
  addShortlist: (formation_id: string, personal_notes = "") =>
    request<{ ok: boolean }>("/api/shortlists", {
      method: "POST",
      body: JSON.stringify({ formation_id, personal_notes }),
    }),
  updateShortlistNote: (formation_id: string, personal_notes: string) =>
    request<{ ok: boolean }>(`/api/shortlists/${encodeURIComponent(formation_id)}`, {
      method: "PATCH",
      body: JSON.stringify({ personal_notes }),
    }),
  removeShortlist: (formation_id: string) =>
    request<{ ok: boolean }>(`/api/shortlists/${encodeURIComponent(formation_id)}`, {
      method: "DELETE",
    }),
  checklists: () => request<ChecklistItem[]>("/api/checklists"),
  toggleChecklist: (item_key: string, is_checked: boolean) =>
    request<ChecklistItem>(`/api/checklists/${encodeURIComponent(item_key)}`, {
      method: "PATCH",
      body: JSON.stringify({ is_checked }),
    }),
  skdPackages: () => request<SkdPackageSummary[]>("/api/skd/packages"),
  skdAttempts: () => request<AttemptSummary[]>("/api/skd/attempts"),
  skdStartAttempt: (payload: {
    package_id: string;
    mode: "simulasi" | "diagnosis" | "latihan" | "skb";
    section?: string | null;
    topic?: string | null;
  }) =>
    request<AttemptState>("/api/skd/attempts", {
      method: "POST",
      body: JSON.stringify(payload),
    }),
  skdGetAttempt: (id: string) =>
    request<AttemptState>(`/api/skd/attempts/${encodeURIComponent(id)}`),
  skdSaveAnswer: (
    id: string,
    position: number,
    payload: { selected_key: string | null; flagged: boolean; client_seq: number },
  ) =>
    request<SaveAnswerResponse>(
      `/api/skd/attempts/${encodeURIComponent(id)}/answers/${position}`,
      {
        method: "PUT",
        body: JSON.stringify(payload),
      },
    ),
  skdFinishAttempt: (id: string) =>
    request<AttemptResult>(
      `/api/skd/attempts/${encodeURIComponent(id)}/finish`,
      { method: "POST" },
    ),
  skdGetResult: (id: string) =>
    request<AttemptResult>(
      `/api/skd/attempts/${encodeURIComponent(id)}/result`,
    ),
  skdBookmarks: () => request<BookmarkItem[]>("/api/skd/bookmarks"),
  skdUpsertBookmark: (question_id: string, note = "") =>
    request<{ ok: boolean }>(
      `/api/skd/bookmarks/${encodeURIComponent(question_id)}`,
      {
        method: "PUT",
        body: JSON.stringify({ note }),
      },
    ),
  skdDeleteBookmark: (question_id: string) =>
    request<{ ok: boolean }>(
      `/api/skd/bookmarks/${encodeURIComponent(question_id)}`,
      { method: "DELETE" },
    ),
  planningOverview: () => request<PlanningOverview>("/api/planning/overview"),
  updateStudyPlan: (payload: {
    weekly_target_sessions: number;
    weekly_target_questions: number;
    focus_topics: string[];
    notes: string;
  }) =>
    request<PlanningOverview>("/api/planning/study-plan", {
      method: "PUT",
      body: JSON.stringify(payload),
    }),
  updatePartnerConsent: (share_progress: boolean) =>
    request<PlanningOverview>("/api/planning/partner-consent", {
      method: "PUT",
      body: JSON.stringify({ share_progress }),
    }),
};

export function formatWibDateTime(iso: string): string {
  try {
    const d = new Date(iso);
    return (
      new Intl.DateTimeFormat("id-ID", {
        timeZone: "Asia/Jakarta",
        day: "numeric",
        month: "short",
        year: "numeric",
        hour: "2-digit",
        minute: "2-digit",
      }).format(d) + " WIB"
    );
  } catch {
    return iso;
  }
}
