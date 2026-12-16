import {createBridge} from './bridge.mjs';
const check = async()=>{
 let seen=[];const b=createBridge(x=>{seen.push(x);return "pong";});let n=0;
 if(await b.invoke("ping")!=="pong"||seen[0]!=="v1:ping")throw Error("ping");n++;
 if(await b.invoke("app.version")!=="pong"||seen[1]!=="v1:app.version")throw Error("version");n++;
 for(const args of [["shell.exec"],["ping","x"],["__proto__"]]){let denied=false;try{await b.invoke(...args)}catch(e){denied=e.message==="IPC_DENIED"}if(!denied)throw Error("denial");n++;}
 if(seen.length!==2)throw Error("transport called for denied input");n++;
 let invalid=false;try{await createBridge(()=>42).invoke("ping")}catch(e){invalid=e.message==="IPC_INVALID_RESPONSE"}if(!invalid)throw Error("response");n++;
 if(!Object.isFrozen(b))throw Error("mutable");n++;
 return n;
};
console.log(`bridge assertions: ${await check()}`);
