import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { AppProvider } from "./store";
import Shell from "./components/Shell";
import Workspace from "./pages/Workspace";
import Explore from "./pages/Explore";
import History from "./pages/History";
import Benchmark from "./pages/Benchmark";
import Analyst from "./pages/Analyst";

export default function App() {
  return (
    <AppProvider>
      <BrowserRouter>
        <Routes>
          <Route element={<Shell />}>
            <Route index element={<Navigate to="/workspace" replace />} />
            <Route path="workspace" element={<Workspace />} />
            <Route path="explore" element={<Explore />} />
            <Route path="history" element={<History />} />
            <Route path="benchmark" element={<Benchmark />} />
            <Route path="analyst" element={<Analyst />} />
            <Route path="*" element={<div className="empty">Page not found.</div>} />
          </Route>
        </Routes>
      </BrowserRouter>
    </AppProvider>
  );
}
