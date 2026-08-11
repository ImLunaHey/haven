import "../test/componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { api } from "../api";
import { data, wrap } from "../test/componentTestHarness";
import HomeRoutineGrid from "./HomeRoutineGrid";

it("runs routines through the backend scene mutation", async () => {
  wrap(<HomeRoutineGrid scenes={data.scenes} />);

  await userEvent.click(screen.getByRole("button", { name: "Run Movie Night" }));

  await waitFor(() => expect(api.activateScene).toHaveBeenCalledWith("scene"));
});

it("renders an intentional empty state", () => {
  wrap(<HomeRoutineGrid scenes={[]} />);
  expect(screen.getByText("No household routines are configured yet.")).toBeInTheDocument();
});
