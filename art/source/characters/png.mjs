import zlib from 'zlib';import fs from 'fs';
export function read(f){const b=fs.readFileSync(f);let p=8,id=[],w,h,bd,ct,pal;while(p<b.length){const n=b.readUInt32BE(p),t=b.toString('latin1',p+4,p+8),d=b.subarray(p+8,p+8+n);if(t=='IHDR'){w=d.readUInt32BE(0);h=d.readUInt32BE(4);bd=d[8];ct=d[9]}if(t=='PLTE')pal=d;if(t=='IDAT')id.push(d);p+=12+n}
const ch={0:1,2:3,3:1,6:4}[ct],bpp=Math.max(1,ch*bd>>3),st=Math.ceil(w*ch*bd/8),r=zlib.inflateSync(Buffer.concat(id)),o=Buffer.alloc(st*h);
for(let y=0;y<h;y++){const f=r[y*(st+1)];for(let x=0;x<st;x++){const v=r[y*(st+1)+1+x],a=x>=bpp?o[y*st+x-bpp]:0,u=y?o[(y-1)*st+x]:0,c=x>=bpp&&y?o[(y-1)*st+x-bpp]:0;let q=0;if(f==1)q=a;if(f==2)q=u;if(f==3)q=a+u>>1;if(f==4){const e=a+u-c,A=Math.abs(e-a),B=Math.abs(e-u),C=Math.abs(e-c);q=A<=B&&A<=C?a:B<=C?u:c}o[y*st+x]=v+q}}
return{w,h,at(x,y){if(ct==3){const i=y*st*8+x*bd,v=o[i>>3]>>(8-bd-(i&7))&((1<<bd)-1);return[pal[v*3],pal[v*3+1],pal[v*3+2]]}const i=y*st+x*ch;return[o[i],o[i+1],o[i+2]]}}}
const T=[...Array(256)].map((_,n)=>{for(let k=0;k<8;k++)n=n&1?0xedb88320^n>>>1:n>>>1;return n>>>0});
const crc=b=>{let c=~0;for(const x of b)c=T[(c^x)&255]^c>>>8;return~c>>>0};
export function write(f,w,h,px){const r=Buffer.alloc((w*3+1)*h);for(let y=0;y<h;y++)for(let x=0;x<w;x++){const c=px(x,y);for(let k=0;k<3;k++)r[y*(w*3+1)+1+x*3+k]=c[k]}
const ck=(t,d)=>{const b=Buffer.alloc(12+d.length);b.writeUInt32BE(d.length,0);b.write(t,4,'latin1');d.copy(b,8);b.writeUInt32BE(crc(b.subarray(4,8+d.length)),8+d.length);return b};
const H=Buffer.alloc(13);H.writeUInt32BE(w,0);H.writeUInt32BE(h,4);H[8]=8;H[9]=2;fs.writeFileSync(f,Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),ck('IHDR',H),ck('IDAT',zlib.deflateSync(r)),ck('IEND',Buffer.alloc(0))]))}
