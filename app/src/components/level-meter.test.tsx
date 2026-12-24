import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { MeterScale } from "./level-meter";

describe("MeterScale", () => {
  it("puts every number where the meter reaches that level", () => {
    render(<MeterScale />);
    // 60 dB from top to bottom, so −12 dB is a fifth down
    expect(screen.getByText("0")).toHaveStyle({ top: "0%" });
    expect(screen.getByText("−12")).toHaveStyle({ top: "20%" });
    expect(screen.getByText("−24")).toHaveStyle({ top: "40%" });
    expect(screen.getByText("−60")).toHaveStyle({ top: "100%" });
  });

  it("marks the target zone from −12 to −6 dB", () => {
    render(<MeterScale orientation="horizontal" />);
    expect(screen.getByTestId("target-zone")).toHaveStyle({ right: "10%", width: "10%" });
    expect(screen.getByText("−12")).toHaveStyle({ right: "20%" });
  });
});
