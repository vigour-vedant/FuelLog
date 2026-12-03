import { useEffect, useState } from "react";
import { database } from "../api/database";
import type { AnalyticsSummary } from "../api/types";
import { PageHeader } from "../components/ui/PageHeader";
import { Surface } from "../components/ui/Surface";
import { localIsoDate, shiftIsoDate } from "../utils/dates";
const S=1_000_000;const v=(n:number)=>new Intl.NumberFormat(undefined,{maximumFractionDigits:1}).format(n/S);
export function AnalyticsPage(){const [period,setPeriod]=useState(7),[report,setReport]=useState<AnalyticsSummary>(),[error,setError]=useState<string>();const end=localIsoDate(),start=shiftIsoDate(end,-(period-1));useEffect(()=>{database.getAnalytics(start,end).then(setReport).catch(()=>setError("FuelLog could not calculate analytics."));},[start,end]);const a=report?.averages;return <div className="tracking-page"><PageHeader eyebrow="LOCAL INSIGHTS" title="Analytics" description="Nutrition and weight summaries calculated from your existing local records."/><div className="period-tabs">{[[1,"Daily"],[7,"Weekly"],[30,"Monthly"]].map(([n,label])=><button className="secondary-button" data-active={period===n} key={n} onClick={()=>setPeriod(n as number)}>{label}</button>)}</div>{error&&<p className="form-error">{error}</p>}{!report?<p className="state-message">Calculating analytics…</p>:<><p className="range-label">{report.start_date} to {report.end_date} · {report.days_in_range} {report.days_in_range===1?"day":"days"}</p><div className="analytics-grid">{[["Average calories",a!.energy_kcal_micros,"kcal"],["Average protein",a!.protein_g_micros,"g"],["Average carbs",a!.carbohydrate_g_micros,"g"],["Average fat",a!.fat_g_micros,"g"]].map(([label,amount,unit])=><Surface key={label as string}><span className="stat-label">{label}</span><strong>{v(amount as number)} <small>{unit as string}</small></strong></Surface>)}</div><div className="analytics-detail"><Surface><h2>Goal adherence</h2><strong>
  {report.goal_adherence_percent == null
    ? "No calorie goal set"
    : `${report.goal_adherence_percent.toFixed(0)}%`}
</strong><p className="muted">Days at or below the daily calorie target, including unlogged days as zero intake.</p></Surface><Surface><h2>Weight change</h2><strong>
  {report.weight_change_kg_micros == null
    ? "Not enough entries"
    : `${report.weight_change_kg_micros > 0 ? "+" : ""}${v(report.weight_change_kg_micros)} kg`}
</strong><p className="muted">Based on entries in this date range.</p></Surface></div><Surface className="history-surface"><h2>Nutrition by recorded day</h2>{report.daily.length===0?<p className="muted">No meals were logged in this range.</p>:<div className="summary-list">{report.daily.map(day=><div key={day.meal_date}><span>{day.meal_date}</span><strong>{v(day.totals.energy_kcal_micros)} kcal</strong><small>P {v(day.totals.protein_g_micros)}g · C {v(day.totals.carbohydrate_g_micros)}g · F {v(day.totals.fat_g_micros)}g</small></div>)}</div>}</Surface></>}</div>}
