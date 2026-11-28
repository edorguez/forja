import { Route, Routes } from "react-router-dom";
import { SiteLayout } from "./components/layout/SiteLayout";
import { CatalogPage } from "./pages/CatalogPage";
import { CourseDocPage } from "./pages/CourseDocPage";
import { CoursePage } from "./pages/CoursePage";
import { LessonPage } from "./pages/LessonPage";
import { NotFoundPage } from "./pages/NotFoundPage";

export function App() {
  return (
    <Routes>
      <Route element={<SiteLayout />}>
        <Route index element={<CatalogPage />} />
        <Route path="courses/:courseSlug" element={<CoursePage />} />
        <Route path="courses/:courseSlug/intro" element={<CourseDocPage kind="intro" />} />
        <Route
          path="courses/:courseSlug/conclusion"
          element={<CourseDocPage kind="conclusion" />}
        />
        <Route path="courses/:courseSlug/lessons/:lessonSlug" element={<LessonPage />} />
        <Route path="*" element={<NotFoundPage />} />
      </Route>
    </Routes>
  );
}
