import { afterEach, describe, expect, it, vi } from "vitest";
import { faultOf, listenForFaults, placeOf } from "../core";

const added: [string, EventListenerOrEventListenerObject][] = [];
const original = window.addEventListener.bind(window);

function listening(tell: (what: string) => Promise<unknown>) {
  vi.spyOn(window, "addEventListener").mockImplementation((type, listener, options) => {
    added.push([type, listener as EventListenerOrEventListenerObject]);
    original(type, listener as EventListenerOrEventListenerObject, options);
  });
  listenForFaults(tell);
  vi.restoreAllMocks();
}

afterEach(() => {
  for (const [type, listener] of added) window.removeEventListener(type, listener);
  added.length = 0;
});

function rejection(reason: unknown) {
  const event = new Event("unhandledrejection");
  Object.assign(event, { reason });
  return event;
}

describe("the place of a fault", () => {
  it("keeps only the file name, the line and the column", () => {
    expect(placeOf("http://localhost:1420/assets/index-3f.js?v=2#x", 12, 7)).toBe(
      "index-3f.js:12:7",
    );
    expect(placeOf("/home/quien/app/main.js", 3, 4)).toBe("main.js:3:4");
    expect(placeOf("C:\\Users\\quien\\app\\main.js", 1, 2)).toBe("main.js:1:2");
  });

  it("says so when there is nothing to place", () => {
    expect(placeOf()).toBe("an unknown file:0:0");
    expect(placeOf("", undefined, 5)).toBe("an unknown file:0:5");
    expect(placeOf("https://x.test/", 9, 9)).toBe("an unknown file:9:9");
  });
});

describe("the name of a fault", () => {
  it("is the name of the error and never its message", () => {
    expect(faultOf(new TypeError("a secret message"))).toBe("TypeError");
    expect(faultOf(new RangeError("x"))).toBe("RangeError");
    const nameless = new Error("x");
    nameless.name = "";
    expect(faultOf(nameless)).toBe("Error");
  });

  it("is only the type of whatever else was thrown", () => {
    expect(faultOf("a secret string")).toBe("string");
    expect(faultOf(42)).toBe("number");
    expect(faultOf(undefined)).toBe("undefined");
    expect(faultOf(null)).toBe("object");
    expect(faultOf({ message: "a secret" })).toBe("object");
  });
});

describe("listening for faults", () => {
  it("tells where a script failed and with what, without the message", () => {
    const tell = vi.fn(() => Promise.resolve());
    listening(tell);
    window.dispatchEvent(
      new ErrorEvent("error", {
        error: new TypeError("a secret message"),
        message: "a secret message",
        filename: "http://localhost/assets/index-9.js",
        lineno: 40,
        colno: 8,
      }),
    );
    expect(tell).toHaveBeenCalledTimes(1);
    expect(tell).toHaveBeenCalledWith("TypeError at index-9.js:40:8");
  });

  it("tells a fault that carries no error object", () => {
    const tell = vi.fn(() => Promise.resolve());
    listening(tell);
    window.dispatchEvent(new ErrorEvent("error", { message: "a secret message" }));
    expect(tell).toHaveBeenCalledWith("object at an unknown file:0:0");
  });

  it("tells a promise that was turned down by its type only", () => {
    const tell = vi.fn(() => Promise.resolve());
    listening(tell);
    window.dispatchEvent(rejection(new Error("a secret message")));
    window.dispatchEvent(rejection("a secret string"));
    expect(tell.mock.calls).toEqual([
      ["a promise was turned down with Error"],
      ["a promise was turned down with string"],
    ]);
  });

  it("never lets what it told leak the message", () => {
    const tell = vi.fn(() => Promise.resolve());
    listening(tell);
    window.dispatchEvent(
      new ErrorEvent("error", {
        error: new Error("a secret message"),
        message: "a secret message",
        filename: "main.js",
        lineno: 1,
        colno: 1,
      }),
    );
    window.dispatchEvent(rejection(new Error("a secret message")));
    for (const [what] of tell.mock.calls as unknown as [string][]) {
      expect(what).not.toContain("secret");
    }
  });

  it("does not break when the log cannot be written to", async () => {
    const tell = vi.fn(() => Promise.reject(new Error("no log")));
    listening(tell);
    window.dispatchEvent(
      new ErrorEvent("error", { error: new Error("x"), filename: "a.js", lineno: 1, colno: 1 }),
    );
    await Promise.resolve();
    expect(tell).toHaveBeenCalledTimes(1);
  });
});
