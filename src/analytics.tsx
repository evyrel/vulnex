import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Comparison =
	| { state: "compared"; added: number; unchanged: number; resolved: number }
	| {
			state: "incompatible";
			reason: "scope" | "revision" | "project" | "profile" | "incomplete";
			unverified: number;
	  };
type Summary = {
	comparison?: Comparison;
	project: string;
	id: number;
	stamp: number;
	status: string;
	parsed: number;
	total: number;
	files: [string, number][];
	categories: Partial<Record<"security" | "quality" | "architecture", number>>;
	severities: Partial<Record<"info" | "low", number>>;
	matches: number | null;
};
export function Analytics({ project, ru }: { project?: string; ru: boolean }) {
	const [data, set] = useState<Summary[]>();
	const [error, fail] = useState(false);
	const [chosen, choose] = useState(project);
	const [scan, select] = useState<number>();
	useEffect(() => {
		let live = true;
		invoke<Summary[]>("analytics")
			.then((items) => {
				if (live) set(items);
			})
			.catch(() => {
				if (live) fail(true);
			});
		return () => {
			live = false;
		};
	}, []);
	const l = (a: string, b: string) => (ru ? a : b);
	if (error)
		return <p role="alert">{l("История недоступна", "History unavailable")}</p>;
	if (!data) return <progress />;
	if (!data.length)
		return <p>{l("Нет сохранённых отчётов", "No saved reports")}</p>;
	const projects = Array.from(new Set(data.map((s) => s.project)));
	const active = chosen ?? projects[0];
	const rows = data.filter((s) => s.project === active);
	const row = rows.find((s) => s.id === scan) ?? rows[0];
	const comparison = row?.comparison;
	const reasons = {
		scope: l("Изменился список проверяемых файлов", "File selection changed"),
		profile: l(
			"Изменены категории или порог",
			"Categories or threshold changed",
		),
		revision: l("Различаются версии анализа", "Analysis versions differ"),
		project: l("Проекты различаются", "Different projects"),
		incomplete: l(
			"Один из аудитов неполный",
			"At least one audit is incomplete",
		),
	};
	const totals = [
		[l("Безопасность", "Security"), row?.categories.security],
		[l("Архитектура", "Architecture"), row?.categories.architecture],
		[l("Качество", "Quality"), row?.categories.quality],
		[l("Совпадения RustSec", "RustSec matches"), row?.matches],
	] as const;
	return (
		<>
			<div className="row">
				<select
					data-private
					aria-label={l("Проект", "Project")}
					value={active}
					onChange={(e) => {
						choose(e.target.value);
						select(undefined);
					}}
				>
					{!projects.includes(active) && (
						<option value={active}>#{active}</option>
					)}
					{projects.map((id) => (
						<option key={id} value={id}>
							#{id}
						</option>
					))}
				</select>
				{row && (
					<select
						aria-label={l("Аудит", "Audit")}
						value={row.id}
						onChange={(e) => select(Number(e.target.value))}
					>
						{rows.map((s) => (
							<option key={s.id} value={s.id}>
								{new Date(s.stamp * 1000).toLocaleString(ru ? "ru" : "en")} ·{" "}
								{s.id}
							</option>
						))}
					</select>
				)}
			</div>
			{!row ? (
				<p>
					{l(
						"У проекта нет сохранённых отчётов",
						"No saved reports for this project",
					)}
				</p>
			) : (
				<article>
					<h2>
						{l("Разобрано файлов", "Parsed files")} · {row.parsed}/{row.total}
					</h2>
					{row.status !== "completed" && (
						<p>{l("Неполное покрытие", "Incomplete coverage")}</p>
					)}
					{totals.map(([label, n]) => (
						<p key={label}>
							{label} · {n ?? "—"}
						</p>
					))}
					<p>
						{l("Сведения", "Info")} · {row.severities.info ?? "—"} 
						{l("Низкая важность", "Low severity")} · {row.severities.low ?? "—"}
					</p>
					{comparison && (
						<section>
							<h2>
								{l(
									"Замечания к коду с прошлого аудита",
									"Source findings since previous audit",
								)}
							</h2>
							{comparison.state === "compared" ? (
								<p>
									{l("Новые", "New")} · {comparison.added} 
									{l("Без изменений", "Unchanged")} · {comparison.unchanged} 
									{l("Нет при повторной проверке", "Absent on recheck")} ·{" "}
									{comparison.resolved}
								</p>
							) : (
								<p>
									{reasons[comparison.reason]} ·{" "}
									{l("Без подтверждения", "Unverified")} ·{" "}
									{comparison.unverified}
								</p>
							)}
						</section>
					)}
					<h2>{l("Файлы с замечаниями", "Files with findings")}</h2>
					{row.files.map(([file, n]) => (
						<p key={file}>
							<span data-private>{file}</span> · {n}
						</p>
					))}
					<p>
						{l(
							"Прочерк означает отсутствие данных по категории.",
							"A dash indicates no recorded count.",
						)}
					</p>
				</article>
			)}
		</>
	);
}
