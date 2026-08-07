import "@testing-library/jest-dom/vitest";
import type { ReactNode } from "react";
import { vi } from "vitest";
class TestResizeObserver { observe() {} unobserve() {} disconnect() {} }
class TestWebSocket { static OPEN=1; onopen?:()=>void; onclose?:()=>void; onmessage?:(event:MessageEvent)=>void; constructor(){queueMicrotask(()=>this.onopen?.())} close(){this.onclose?.()} }
Object.assign(globalThis,{
  ResizeObserver:TestResizeObserver,
  WebSocket:TestWebSocket,
  matchMedia:()=>({matches:false,addEventListener:vi.fn(),removeEventListener:vi.fn()})
});
vi.mock("recharts",async()=>{const actual=await vi.importActual<typeof import("recharts")>("recharts");return{...actual,ResponsiveContainer:({children}:{children:ReactNode})=><div>{children}</div>}});
