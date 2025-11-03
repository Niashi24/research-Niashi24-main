import "./App.css";
import { createBrowserRouter, Outlet, RouterProvider } from "react-router-dom";
import Work from "./Work";
import Header from "./components/Header";
import Stats from "./Stats";

const router = createBrowserRouter([
  {
    Component: AppWithHeader,
    children: [
      { index: true, Component: Work },
      { path: "/stats", Component: Stats }
    ]
  },
]);

function App() {
  return (
    <>
      <RouterProvider router={router} />
    </>
  );
}

function AppWithHeader() {
  return (
    <>
      <Header />
      <Outlet />
    </>
  );
};

export default App;
