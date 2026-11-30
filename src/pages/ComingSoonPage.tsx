import { PageHeader } from "../components/ui/PageHeader";
import { Surface } from "../components/ui/Surface";
interface ComingSoonPageProps { section: string; }
export function ComingSoonPage({ section }: ComingSoonPageProps) { return <div className="coming-soon-page"><PageHeader eyebrow="UPCOMING WORKSPACE" title={section} description="This area is part of the FuelLog foundation and will be introduced in a future development phase." /><Surface className="coming-soon-surface"><div aria-hidden="true" className="empty-indicator" /><h2>Not available yet</h2><p>The application shell and navigation are ready. Functionality for {section.toLowerCase()} has not been implemented yet.</p></Surface></div>; }
