import { Route, Routes } from "react-router-dom";
import { DocsLayout } from "./components/DocsLayout";
import { ArchitecturePage } from "./pages/ArchitecturePage";
import { CompatibilityPage } from "./pages/CompatibilityPage";
import { GettingStartedPage } from "./pages/GettingStartedPage";
import { NotFoundPage } from "./pages/NotFoundPage";
import { OverviewPage } from "./pages/OverviewPage";

export const App = () => (
  <Routes>
    <Route element={<DocsLayout />}>
      <Route element={<OverviewPage />} index />
      <Route element={<GettingStartedPage />} path="getting-started" />
      <Route element={<ArchitecturePage />} path="architecture" />
      <Route element={<CompatibilityPage />} path="compatibility" />
      <Route element={<NotFoundPage />} path="*" />
    </Route>
  </Routes>
);
