import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import MediaArtwork from "./MediaArtwork";

afterEach(cleanup);

describe("MediaArtwork", () => {
  it("renders remote artwork when it is available", () => {
    render(<MediaArtwork src="/api/media/items/movie/image" title="Arrival" />);

    expect(screen.getByRole("img", { name: "Arrival artwork" })).toHaveAttribute(
      "src",
      "/api/media/items/movie/image",
    );
  });

  it("centres a helpful fallback when artwork cannot load", () => {
    render(<MediaArtwork src="/api/media/items/missing/image" title="Arrival" />);

    fireEvent.error(screen.getByRole("img", { name: "Arrival artwork" }));

    const fallback = screen.getByRole("img", { name: "Arrival artwork unavailable" });
    expect(fallback).toHaveClass("grid", "place-items-center", "text-center");
    expect(fallback).toHaveTextContent("Artwork unavailable");
  });

  it("uses the same centred fallback when no artwork is advertised", () => {
    render(<MediaArtwork title="Arrival" />);

    expect(screen.getByRole("img", { name: "Arrival artwork unavailable" })).toHaveClass(
      "place-items-center",
    );
  });
});
