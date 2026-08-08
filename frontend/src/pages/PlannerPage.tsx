import CalendarPanel from "../components/CalendarPanel";
import ConversationPanel from "../components/ConversationPanel";
import TodoPanel from "../components/TodoPanel";
import WeatherPanel from "../components/WeatherPanel";
import Page from "../components/Page";

export default function PlannerPage() {
  return (
    <Page title="Planner" sub="The small things your home can remember for you">
      <div className="planner-grid">
        <ConversationPanel />
        <TodoPanel />
        <CalendarPanel />
        <WeatherPanel />
      </div>
    </Page>
  );
}
