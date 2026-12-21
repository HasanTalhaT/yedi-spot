'use strict';
importScripts('engine.js','bars15.js','protect.js','portfolio.js','metrics15.js','pilot17.js');
onmessage=({data:{data,list,config}})=>{
 try{postMessage(Pilot17.evaluate(data,list,config))}catch(e){postMessage({error:e.message})}
};
