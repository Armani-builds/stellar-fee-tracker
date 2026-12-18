import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import { DashboardShell } from "./DashboardShell";

describe("DashboardShell", () => {
  it("announces the initial loading state to assistive technology", () => {
    render(
      <DashboardShell
        initialData={{
          current: null,
          history: null,
          trend: null,
          insights: null,
          error: null,
        }}
      />,
    );

    expect(screen.getByRole("status")).toHaveTextContent("Loading fee data");
    expect(screen.getByRole("main")).toHaveAttribute("aria-busy", "true");
  });
});
