import { useState } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { DialogManagerProvider } from "@lucid-softworks/dialog-manager";
import { BrowserRouter, useLocation } from "react-router-dom";
import Shell from "./Shell";
import "./index.css";
import ThemeProvider from "./ThemeProvider";
import "./i18n";

function RoutedShell() {
  const location = useLocation();
  return (
    <DialogManagerProvider navigationKey={location.key}>
      <Shell />
    </DialogManagerProvider>
  );
}

export default function App() {
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: { queries: { refetchOnWindowFocus: false } },
      }),
  );
  return (
    <QueryClientProvider client={queryClient}>
      <ThemeProvider>
        <BrowserRouter>
          <RoutedShell />
        </BrowserRouter>
      </ThemeProvider>
    </QueryClientProvider>
  );
}
