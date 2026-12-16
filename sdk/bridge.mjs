// Injected transport only; not a native IPC binding or full Electron implementation.
export function createBridge(invoke) {
 if(typeof invoke!=="function") throw new TypeError("invoke function required");
 const allowed=new Set(["ping","app.version"]);
 return Object.freeze({invoke:async(channel,...args)=>{
  if(!allowed.has(channel)||args.length!==0) throw new Error("IPC_DENIED");
  const result=await invoke("v1:"+channel);
  if(typeof result!=="string"||result.length>128) throw new Error("IPC_INVALID_RESPONSE");
  return result;
 }});
}
