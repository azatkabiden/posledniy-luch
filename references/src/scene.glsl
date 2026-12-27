#ifndef MOFF
#define MOFF vec2(20.3,7.7)
#endif
// SCENE: 0 sunset on the ridge, 1 dawn in the forest above the clouds, 2 evening with lanterns
// STYLE: 0 cinema, 1 gouache, 2 toy world
#define PI 3.14159265
uniform vec2 uRes; uniform int uFrame;
out vec4 outCol;

uint S;
float rnd(){ S=S*747796405u+2891336453u; uint w=((S>>((S>>28u)+4u))^S)*277803737u; return float((w>>22u)^w)/4294967296.; }
uint hu(uint x){ x^=x>>16; x*=0x7feb352du; x^=x>>15; x*=0x846ca68bu; x^=x>>16; return x; }
float hash(vec2 p){ ivec2 i=ivec2(floor(p)); return float(hu(uint(i.x)*1597334673u ^ hu(uint(i.y)*3812015801u+77u)))/4294967296.; }
vec4 hash4(vec2 p){ ivec2 i=ivec2(floor(p)); uint a=hu(uint(i.x)*1597334673u ^ hu(uint(i.y)*3812015801u+177u)); uint b=hu(a+11u),c=hu(b+11u),d=hu(c+11u); return vec4(a,b,c,d)/4294967296.; }
float hash3(vec3 p){ ivec3 i=ivec3(floor(p)); return float(hu(uint(i.x)*1597334673u ^ hu(uint(i.y)*3812015801u ^ hu(uint(i.z)*2798796415u))))/4294967296.; }
float noise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
  return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
vec3 noised(vec2 p){ vec2 i=floor(p),f=fract(p); vec2 u=f*f*f*(f*(f*6.-15.)+10.),du=30.*f*f*(f*(f-2.)+1.);
  float a=hash(i),b=hash(i+vec2(1,0)),c=hash(i+vec2(0,1)),d=hash(i+vec2(1,1));
  return vec3(a+(b-a)*u.x+(c-a)*u.y+(a-b-c+d)*u.x*u.y, du*(vec2(b-a,c-a)+(a-b-c+d)*u.yx)); }
float noise3(vec3 p){ vec3 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
  return mix(mix(mix(hash3(i),hash3(i+vec3(1,0,0)),f.x),mix(hash3(i+vec3(0,1,0)),hash3(i+vec3(1,1,0)),f.x),f.y),
             mix(mix(hash3(i+vec3(0,0,1)),hash3(i+vec3(1,0,1)),f.x),mix(hash3(i+vec3(0,1,1)),hash3(i+vec3(1,1,1)),f.x),f.y),f.z); }
float fbm(vec2 p){ float s=0.,a=.5; for(int i=0;i<5;i++){ s+=a*noise(p); p=mat2(1.6,1.2,-1.2,1.6)*p+3.1; a*=.5; } return s; }
float fbm3(vec3 p){ return .55*noise3(p)+.27*noise3(p*2.1+5.)+.13*noise3(p*4.3+9.)+.06*noise3(p*8.7); }
float smin(float a,float b,float k){ float h=max(k-abs(a-b),0.)/k; return min(a,b)-h*h*k*.25; }
float smax(float a,float b,float k){ return -smin(-a,-b,k); }
float sq(float x){ return x*x; }
mat2 rot(float a){ float c=cos(a),s=sin(a); return mat2(c,-s,s,c); }

// ---------- scene settings ----------
#if SCENE==0
const vec3 SUN=normalize(vec3(.66,.155,1.)); const vec3 SUNC=vec3(1.,.50,.22)*8.; const float SLOPE=.30;
#elif SCENE==1
const vec3 SUN=normalize(vec3(-.36,.17,1.)); const vec3 SUNC=vec3(1.,.62,.36)*7.; const float SLOPE=.25;
#else
const vec3 SUN=normalize(vec3(-.6,-.03,1.)); const vec3 SUNC=vec3(0.); const float SLOPE=.21;
#endif

#if SCENE==0
const float TA=3.1,TW=.22,TP=.35;
#else
const float TA=2.3,TW=.25,TP=.35;
#endif
float trackX(float z){ return TA*(sin(z*TW+TP)-sin(TP)); }

// ---------- terrain ----------
float mountains(vec2 p,int oct){
  vec2 q=p/2100.+vec2(3.7,1.9)+float(SCENE)*vec2(5.3,2.1)+(SCENE==0?MOFF:vec2(0.));
  float a=0.,b=1.; vec2 d=vec2(0.);
  for(int i=0;i<oct;i++){ vec3 n=noised(q); d+=n.yz; a+=b*n.x/(1.+dot(d,d)); b*=.5; q=mat2(1.6,1.2,-1.2,1.6)*q; }
  return a;
}
float heroPeak(vec2 p){
#if SCENE==0
  vec2 c=vec2(-900.,6300.); float R=3400.,H=1150.;
#elif SCENE==1
  vec2 c=vec2(1050.,6000.); float R=3300.,H=1330.;
#else
  vec2 c=vec2(1150.,5600.); float R=3300.,H=1230.;
#endif
  vec2 q=p-c; q+=80.*(vec2(noise(p/380.),noise(p/380.+9.))-.5)+420.*(vec2(noise(p/1700.),noise(p/1700.+9.))-.5);
  float r=length(q)/R,a=atan(q.y,q.x);
  float rid=abs(sin(a*1.5+.6+1.6*r))+.35*abs(sin(a*3.5+2.+4.*r));
  return H*1.30*pow(max(1.-r*(.70+.34*rid),0.),1.75);
}
float baseH(vec2 p){
  float y=smax(-SLOPE*p.y,-230.,70.);
  float near=1.-smoothstep(300.,700.,length(p));
  float r=0.;
#if SCENE==0
  r+=3.2*(noise(p*.028+4.)-.5)+.55*(noise(p*.13)-.5);
  r-=.0035*p.x*p.x*(1.-smoothstep(20.,90.,abs(p.x)))+smoothstep(20.,90.,abs(p.x))*9.;
#elif SCENE==1
  r+=2.6*(noise(p*.03+1.)-.5)+.6*(noise(p*.14)-.5);
  r+=2.2*smoothstep(5.,16.,abs(p.x));
#else
  r+=1.2*(noise(p*.03+2.)-.5)*smoothstep(4.,9.,abs(p.x));
  r+=.9*smoothstep(5.4,8.5,abs(p.x))+.5*(noise(p*.2)-.5)*smoothstep(5.2,8.,abs(p.x));
#endif
  return y+r*near;
}
float height(vec2 p,int oct){
  float y=baseH(p);
  float L=length(p); float m=smoothstep(900.,3600.,L);
  if(m>0.){
    float a=mountains(p,oct);
    y+=m*(470.*pow(a,1.3)-150.+heroPeak(p)*(.9+.14*a));
  }
  return y;
}
float detail(vec2 p){ // board track, ripples, corduroy
  float h=0.;
#if STYLE!=2
  #if SCENE==2&&STYLE==1
  float flatP=1.-smoothstep(4.6,5.4,abs(p.x));
  h+=flatP*.0045*sin(p.x*2.*PI/.30)+(1.-flatP)*.04*(noise(p*1.7)-.5);
  #elif SCENE==2
  float flatP=1.-smoothstep(4.6,5.4,abs(p.x));
  h+=flatP*.012*sin(p.x*2.*PI/.17)+(1.-flatP)*.06*(noise(p*1.7)-.5);
  #else
  vec2 w=p*mat2(.9,.42,-.42,.9);
  h+=.045*(noise(w*vec2(.7,2.4))-.5)+.018*(noise(w*vec2(3.,9.))-.5)+.007*(noise(p*23.)-.5);
  #endif
#endif
  if(p.y<.35&&p.y>-40.){
    float sl=TA*TW*cos(p.y*TW+TP);
    float d=abs(p.x-trackX(p.y))/sqrt(1.+sl*sl);
    float n=noise(p*17.);
    float e=1.-smoothstep(-.1,.35,p.y);
    float k=SCENE==2?.45:1.;
    h+=e*k*(-.13*(1.-smoothstep(.09,.21,d))+(.055+.03*n)*exp(-sq((d-.3)/.11))+.03*n*exp(-sq((d-.55)/.25)));
  }
  return h;
}

// ---------- firs ----------
const float CELL=7.;
float treeDensity(vec2 c){
#if SCENE==0
  float s=abs(c.x+3.); if(s<17.||c.y<4.) return 0.;
  return c.y>240.?0.:.62*smoothstep(.42,.6,noise(c*.03+7.));
#elif SCENE==1
  float s=abs(c.x-1.5*sin(c.y*.05)); if(s<7.6) return 0.;
  if(c.y<-4.) return 0.;
  return .86;
#else
  float s=abs(c.x); if(s<11.||c.y<2.) return 0.;
  if(c.y>24.&&c.y<95.&&s<36.) return 0.;
  return .72;
#endif
}
float fir(vec3 p,float H,float R,float sd,out float snow){
  snow=0.; float r=length(p.xz); float y=p.y/H;
  float cone=(r-R*(1.-y))*.93; float bound=max(max(cone,p.y-H-.1),-p.y-.3);
  if(bound>.9) return bound-.45;
  float d=max(length(p.xz)-.02*H*(1.-y),p.y-H);
#if STYLE==0
  float sp=.052*H; float y0=.09*H; float L0=floor((p.y-y0)/sp);
  float ang=atan(p.z,p.x); float best=1e9;
  for(int i=0;i<4;i++){
    float L=L0+float(i); float yL=y0+L*sp; if(yL<y0-.01||yL>H*.985) continue;
    vec2 hs=vec2(L+sd*91.,sd*57.);
    float rl=R*pow(1.-yL/H,.82)*(.86+.28*hash(hs)); if(r>rl*1.2+.8) { best=min(best,r-rl*1.3-.3); continue; }
    float n=floor(6.+min(rl*2.6,6.)); float sec=2.*PI/n; float a0=ang+hash(hs+3.)*6.28;
    float id=floor(a0/sec+.5); float a=a0-id*sec;
    vec4 hb=hash4(vec2(id+20.+L*13.,sd*200.)); float bl=rl*(.62+.52*hb.x);
    float x=r*cos(a),z=r*sin(a),u=clamp(x/bl,0.,1.);
    float cy=yL+(hb.y-.5)*sp*1.3-(.50+.28*hb.z)*x+.34*x*u*u; float w=bl*.31*sqrt(u+.02)*(1.15-u*.95); float th=.03+.12*w+.035*bl;
    float ny=p.y-cy; float puff=.05+.10*bl*(1.-u*.6);
    float dy=ny>0.?max(ny-puff,0.):max(-ny-th,0.);
    float dd=length(vec3(max(x-bl,0.),dy,max(abs(z)-w,0.)))-.02;
    if(dd<best){ best=dd; snow=ny; }
  }
  d=min(d,best);
  if(d<.25){ float n=noise3(p*9.)*.6+noise3(p*23.)*.4; float und=smoothstep(.06,-.04,snow); d-= (n-.45)*mix(.07,.17,und); snow+=(n-.5)*.13; }
  return d*.62;
#elif STYLE==1
  float nL=floor(4.+3.*fract(sd*7.)); float t=clamp((y-.1)/.9,0.,1.)*nL; float f=fract(t),l=floor(t);
  float a=atan(p.z,p.x); float rr=R*(1.-l/nL)*(1.-f*(l>nL-1.5?1.:.62))*(1.+.07*sin(a*7.+l*2.+sd*30.))*(y<.1?0.:1.);
  snow=f-.42+.16*sin(a*5.+l*3.+sd*9.); d=min(d,(r-rr)*.55); return max(d,p.y-H)*.8;
#else
  float b=1e9; snow=-1.;
  for(int i=0;i<4;i++){ float k=float(i); float yc=H*(.16+.20*k); float hh=H*.34*(1.-k*.06); float rr=R*1.12*(1.-k*.215);
    vec3 q=p-vec3(0,yc,0); float v=clamp(q.y/hh,0.,1.); float dd=length(vec2(max(r-rr*(1.-v)*.86,0.),q.y-clamp(q.y,0.,hh)))-.13*rr;
    if(dd<b) snow=v-.42+.10*sin(atan(p.z,p.x)*5.+k*2.+sd*20.); b=smin(b,dd,.12); }
  return min(d,b)*.75;
#endif
}
float gTreeSnow; float gTreeId;
float trees(vec3 p){
  vec2 ic=floor(p.xz/CELL); vec2 c=(ic+.5)*CELL; vec2 f=p.xz-c;
  vec2 eb=CELL*.5-abs(f); float edge=max(min(eb.x,eb.y),0.)+.12;
  vec4 h=hash4(ic+vec2(float(SCENE)*31.,5.));
  if(h.x>=treeDensity(c)) return edge;
  float H=mix(5.,SCENE==1?14.:11.5,h.w); float R=H*(STYLE==2?.27:.215)*(1.-.15*h.y);
#if STYLE==2
  H*=.72;
#endif
  R=min(R,2.7); vec2 j=(h.yz-.5)*(CELL-2.*R)*.95; vec2 tp=c+j;
  vec3 q=p-vec3(tp.x,0,tp.y); float bq=length(q.xz)-R; if(bq>1.5) return min(edge,bq);
  q.y-=baseH(tp)-.15; float s; q.xz+=q.y*q.y*.0012*(h.zy-.5);
  float d=fir(q,H,R,h.z,s); gTreeSnow=s; gTreeId=h.w;
  return min(d,edge);
}
float farTrees(vec2 p,float y,float L){ // distant forest as terrain
  if(L<420.) return 0.;
  float cs=12.; vec2 ic=floor(p/cs); vec4 h=hash4(ic+3.);
  float dens=smoothstep(.36,.6,noise(p/230.+2.))*smoothstep(130.,-60.,y+60.*noise(p/90.))*smoothstep(420.,700.,L);
  if(h.x>dens) return 0.;
  vec2 f=p-(ic+.3+.4*h.yz)*cs; float H=7.+8.*h.w; return max(H*(1.-length(f)/(3.+1.2*h.y)),0.);
}

// ---------- rider ----------
vec3 RP; const float YAW=.56; const float LEAN=.33; 
float cap(vec3 p,vec3 a,vec3 b,float r1,float r2){ vec3 pa=p-a,ba=b-a; float h=clamp(dot(pa,ba)/dot(ba,ba),0.,1.); return length(pa-ba*h)-mix(r1,r2,h); }
float rbox(vec3 p,vec3 b,float r){ vec3 q=abs(p)-b+r; return length(max(q,0.))+min(max(q.x,max(q.y,q.z)),0.)-r; }
vec3 toRider(vec3 p){
  vec3 q=p-RP; float a=atan(SLOPE); q.yz=mat2(cos(a),-sin(a),sin(a),cos(a))*q.yz; // the plane of the slope
  float c=cos(YAW),s=sin(YAW); q=vec3(c*q.x-s*q.z,q.y,s*q.x+c*q.z); q.x=-q.x; 
  return q;
}
vec3 leanR(vec3 q,float a){ float c=cos(a),s=sin(a); return vec3(c*q.x-s*q.y,s*q.x+c*q.y,q.z); }
const vec3 LAMPL=vec3(-.35,.83,-.12);
vec3 fromRider(vec3 q,float lean){ float c=cos(lean),s=sin(lean); q=vec3(c*q.x+s*q.y,-s*q.x+c*q.y,q.z); q.x=-q.x;
  c=cos(YAW);s=sin(YAW); q=vec3(c*q.x+s*q.z,q.y,-s*q.x+c*q.z); float a=atan(SLOPE); c=cos(a);s=sin(a); q.yz=vec2(c*q.y-s*q.z, s*q.y+c*q.z); 
  return q; }
vec2 mn(vec2 a,vec2 b){ return a.x<b.x?a:b; }
vec2 rider(vec3 pw){
  vec3 q0=toRider(pw); float bs=length(q0-vec3(.3,.85,-.2))-1.75; if(bs>.6) return vec2(bs,3.);
  vec2 res=vec2(1e9,3.);
  // board
  vec3 b=leanR(q0,LEAN); b.y-=.05; float bz=abs(b.z); b.y-=.30*pow(max(bz-.56,0.),1.6)*1.7;
  float wd=(STYLE==2?.165:.128)+.022*smoothstep(.2,.7,bz); vec2 bq=vec2(b.x,max(bz-.62,0.)); float bd=length(bq)-wd; bd=max(max(abs(b.x)-wd,bz-.80),length(vec2(b.x,max(bz-.66,0.)))-wd);
  res=mn(res,vec2(length(max(vec2(bd,abs(b.y)-.008),0.))+min(max(bd,abs(b.y)-.008),0.)-.007,7.));
  vec3 q=leanR(q0,LEAN);
#if STYLE==2
  float hs=1.75;
#else
  float hs=1.;
#endif
  // bindings and boots
  vec3 s=q; s.z=abs(s.z)-.27; res=mn(res,vec2(rbox(s-vec3(0,.10,0),vec3(.075,.05,.065),.02),13.));
  float boot=min(cap(s,vec3(-.07,.12,0),vec3(.10,.115,0),.066,.055),cap(s,vec3(-.055,.14,0),vec3(-.01,.30,.01),.07,.078)); res=mn(res,vec2(boot-(STYLE==2?.028:0.),14.));
  // legs
  float fold=.010*sin(q.y*46.+4.*noise3(q*7.))+.016*(noise3(q*vec3(9,14,9))-.5);
  float leg=1e9;
  leg=min(leg,smin(cap(q,vec3(-.01,.26,.28),vec3(.23,.50,.30),.092,.093),cap(q,vec3(.23,.50,.30),vec3(-.09,.70,.10),.093,.125),.05));
  leg=min(leg,smin(cap(q,vec3(-.01,.26,-.28),vec3(.25,.47,-.22),.092,.093),cap(q,vec3(.25,.47,-.22),vec3(-.09,.70,-.08),.093,.125),.05));
  leg=smin(leg,cap(q,vec3(-.10,.72,-.07),vec3(-.10,.72,.09),.135,.135),.06); res=mn(res,vec2(leg+fold*.8-(STYLE==2?.032:0.),4.));
  // jacket
  float t=cap(q,vec3(-.09,.76,.01),vec3(.05,1.21,.04),.165,.165); t=smin(t,cap(q,vec3(.045,1.27,-.12),vec3(.05,1.27,.20),.10,.10),.12);
  float arF=smin(cap(q,vec3(.05,1.28,.21),vec3(.15,1.08,.43),.075,.066),cap(q,vec3(.15,1.08,.43),vec3(.27,1.03,.66),.066,.052),.03);
  float arB=smin(cap(q,vec3(.045,1.28,-.14),vec3(-.04,1.10,-.38),.075,.066),cap(q,vec3(-.04,1.10,-.38),vec3(.08,1.13,-.62),.066,.052),.03);
  float jk=smin(t,min(arF,arB),.05)+fold; jk=smin(jk,length((q-vec3(-.07,1.38,.05))*vec3(1,1.3,1))-.105,.07);
  if(STYLE==2) jk-=.035;
  res=mn(res,vec2(jk,3.));
  float gl=min(cap(q,vec3(.28,1.03,.68),vec3(.33,1.03,.76),.056,.046),cap(q,vec3(.085,1.135,-.64),vec3(.12,1.17,-.70),.056,.046)); res=mn(res,vec2(gl-(STYLE==2?.026:0.),14.));
  // backpack
  vec3 k=q-vec3(-.20,1.07,.03); k.xy=rot(-.29)*k.xy; float bp=rbox(k,vec3(.095,.21,.145),.06)+fold*.4; bp=min(bp,rbox(k-vec3(-.10,-.06,0),vec3(.04,.10,.105),.03)); res=mn(res,vec2(bp,15.));
  float rl=max(length(k.xy-vec2(-.01,.255))-.062,abs(k.z)-.17); res=mn(res,vec2(rl,16.));
  // head
  vec3 hd=vec3(.105,1.52,.075); vec3 h=(q-hd)/hs; h.y+=(hs-1.)*-.07; vec3 hh=h; hh.xz=rot(.75)*hh.xz; // looks ahead, in the direction of travel
  float face=length(h*vec3(1.,.9,1.))-.098; res=mn(res,vec2(face*hs,5.));
  float bn=max(length((hh-vec3(-.012,.02,0))*vec3(1,.92,1))-.118,-(hh.y-.012+.10*hh.x)); bn=min(bn,length(vec2(max(abs(length(hh.xz+vec2(.012,0.))-.112)-.008,0.),max(abs(hh.y-.03+.10*hh.x)-.026,0.)))-.008);
  bn+=.0045*sin(atan(hh.z,hh.x)*34.)*smoothstep(.16,.08,hh.y); res=mn(res,vec2(bn*hs,6.));
  float pom=length(hh-vec3(-.03,.175,0))-.048+.018*(noise3(hh*70.)-.5); res=mn(res,vec2(pom*hs,8.));
  float gg=max(abs(length(hh.xz)-.112)-.014,abs(hh.y+.015)-.036); gg=max(gg,-hh.x+.02); res=mn(res,vec2(gg*hs,17.));
  // scarf
  float sc=length(vec2(length((q-vec3(.075,1.40,.065)).xz)-.092,(q.y-1.405)*.8))-.044; 
  vec3 w=q-vec3(-.02,1.41,.0); float u=clamp(-w.z,0.,.80); w.y+=.30*u-.10*sin(u*9.+.5)*u; w.x+=.08*sin(u*8.+1.)*u+.42*u; float tl=length(vec3(max(abs(w.y)-.062-.02*u,0.),max(abs(w.x)-.006,0.),w.z+u))-.009; 
  res=mn(res,vec2(min(sc,tl),8.));
  // lantern on the backpack
  vec3 l=q-LAMPL; float lg=rbox(l,vec3(.036,.052,.036),.012); float lc=min(rbox(l-vec3(0,.064,0),vec3(.045,.012,.045),.008),rbox(l+vec3(0,.060,0),vec3(.043,.009,.043),.006)); lc=min(lc,abs(length(l.xy-vec2(0,.10))-.032)+abs(l.z)*.7-.005); 
  res=mn(res,vec2(lg,12.)); res=mn(res,vec2(lc,13.));
  res.x*=.72; return res;
}

// ---------- lamps and cabins ----------
#if SCENE==2
#define NLP 14
#define NCB 5
#define NL 20
const float PX=5.3,PS=11.;
vec3 LP[NL]; vec3 LC[NL]; vec3 CB[NCB]; float CR[NCB];
void initScene(){
  for(int i=0;i<NLP;i++){ float sd=(i&1)==0?-1.:1.; float z=float(i/2)*PS-1.+(sd>0.?PS*.5:0.); float x=sd*PX; LP[i]=vec3(x-sd*.42,baseH(vec2(x,z))+2.72,z); LC[i]=vec3(1.,.50,.17)*17.; }
  CB[0]=vec3(-15.5,0,37.);CB[1]=vec3(16.,0,46.);CB[2]=vec3(-17.,0,58.);CB[3]=vec3(15.5,0,70.);CB[4]=vec3(-15.,0,82.);
  CR[0]=-.75;CR[1]=.8;CR[2]=-.4;CR[3]=.55;CR[4]=-.7;
  for(int i=0;i<NCB;i++){ CB[i].y=baseH(CB[i].xz)-.2; vec2 o=rot(-CR[i])*vec2(0.,-4.7); LP[NLP+i]=CB[i]+vec3(o.x,1.9,o.y); LC[NLP+i]=vec3(1.,.52,.2)*26.; }
  LP[NL-1]=RP+fromRider(LAMPL,LEAN); LC[NL-1]=vec3(1.,.55,.2)*3.2;
}
vec2 cabin(vec3 p,int i){
  vec3 q=p-CB[i]; q.xz=rot(CR[i])*q.xz; float bs=length(q-vec3(0,2.4,0))-5.6; if(bs>1.) return vec2(bs,9.);
  float ax=abs(q.x); vec2 n=normalize(vec2(2.2,3.2)); float rf=dot(vec2(ax,q.y-4.9),n);
  float logs=STYLE==1?0.:.05*abs(sin(q.y*PI/.30));
  float wall=max(max(ax-2.35+logs,abs(q.z)-3.+logs),rf+.05); vec2 res=vec2(wall,9.);
  float lim=max(ax-3.25,abs(q.z)-3.7); res=mn(res,vec2(max(max(rf-.1,-rf-.02),lim),18.));
  float nn=STYLE==1?0.:.10*(noise(q.xz*1.1)-.5); vec3 sq=vec3(max(ax-3.05,0.),max(abs(rf-.36)-.10+nn,0.),max(abs(q.z)-3.5,0.)); res=mn(res,vec2(length(sq)-.24,10.));
  float ch=rbox(q-vec3(1.1,4.7,.9),vec3(.36,1.1,.36),.04); res=mn(res,vec2(ch,19.)); res=mn(res,vec2(rbox(q-vec3(1.1,5.92,.9),vec3(.44,.16,.44),.14),10.));
  res=mn(res,vec2(rbox(q-vec3(0,.15,-3.6),vec3(1.7,.25,.8),.05),18.));
  // windows
  vec3 w=q; w.x=abs(abs(w.x)-1.35); float w1=max(rbox(w-vec3(0,1.75,-3.),vec3(.52,.55,.07),.01),0.);
  float w2=rbox(q-vec3(0,3.55,-3.),vec3(.42,.40,.07),.01); vec3 v=q; v.z=abs(v.z)-1.2; v.x=abs(v.x); float w3=rbox(v-vec3(2.35,1.75,0),vec3(.07,.55,.55),.01);
  res=mn(res,vec2(min(min(w1,w2),w3),11.)); res=mn(res,vec2(rbox(q-vec3(0,1.25,-3.),vec3(.48,1.0,.08),.02),20.));
  return vec2(res.x*.85,res.y);
}
vec2 lamps(vec3 p){
  float side=p.x<0.?-1.:1.; float zo=-1.+(side>0.?PS*.5:0.); float k=clamp(floor((p.z-zo)/PS+.5),0.,6.); int i=int(k)*2+(side>0.?1:0);
  vec3 l=p-LP[i]; vec3 q=l; float px=q.x-side*.42; 
  vec2 res=vec2(max(length(vec2(px,q.z))-.055,q.y-.42),18.); res=mn(res,vec2(cap(q,vec3(side*.45,.30,0),vec3(-.04,.36,0),.03,.022),18.)); res=mn(res,vec2(rbox(q-vec3(side*.42,.46,0),vec3(.10,.07,.10),.05),10.));
  float g=rbox(q,vec3(.10,.145,.10),.03); res=mn(res,vec2(g,12.));
  float c=min(rbox(q-vec3(0,.175,0),vec3(.145,.028,.145),.012),rbox(q+vec3(0,.165,0),vec3(.12,.02,.12),.01)); vec3 a=abs(q); c=min(c,max(length(a.xz-.112)-.012,a.y-.17)); c=min(c,max(length(q.xz)-.012,abs(q.y-.27)-.09)); res=mn(res,vec2(c,13.));
  res=mn(res,vec2(rbox(q-vec3(0,.225,0),vec3(.12,.035,.12),.034),10.));
  // fairy lights along the trail
  float z0=zo+floor((p.z-zo)/PS)*PS; if(z0>=zo-.1&&z0<zo+PS*5.9){ int j=int(floor((z0-zo)/PS+.5))*2+(side>0.?1:0); vec3 A=LP[j]+vec3(side*.42,.40,0),B=LP[j+2]+vec3(side*.42,.40,0); float u=clamp((p.z-A.z)/PS,0.,1.);
    vec3 C=mix(A,B,u); C.y-=1.05*4.*u*(1.-u); float w=length(p.xy-C.xy); res=mn(res,vec2(w*.8-.009,13.));
    float ub=(floor(u*13.)+.5)/13.; vec3 D=mix(A,B,ub); D.y-=1.05*4.*ub*(1.-ub)+.075; res=mn(res,vec2(length((p-D)*vec3(1,.8,1))-.042,21.)); }
  return res;
}
#else
#define NL 1
vec3 LP[NL]; vec3 LC[NL];
void initScene(){ LP[0]=RP+fromRider(LAMPL,LEAN); LC[0]=vec3(1.,.55,.2)*(SCENE==1?.5:.35); }
#endif

// ---------- distance field ----------
vec2 mapNear(vec3 p){
  float hb=p.y-baseH(p.xz); vec2 res=vec2(hb*.85,1.);
  if(hb<.5) res.x=(hb-detail(p.xz))*.72;
  if(hb<16.){ float t=trees(p); if(t<res.x) res=vec2(t,2.); }
  res=mn(res,rider(p));
#if SCENE==2
  if(p.z<90.&&abs(p.x)<8.) res=mn(res,lamps(p)); else if(abs(p.x)>=8.) res.x=min(res.x,max(abs(p.x)-7.,.3));
  for(int i=0;i<NCB;i++) res=mn(res,cabin(p,i));
#endif
  return res;
}
const float NEAR=230.;
float hFar(vec2 p,int oct){ float y=height(p,oct); return y+farTrees(p,y,length(p)); }
vec2 march(vec3 ro,vec3 rd){ // x=t, y=mat
  float t=.05; vec2 r=vec2(1.,0.);
  for(int i=0;i<480;i++){ vec3 p=ro+rd*t; r=mapNear(p); if(abs(r.x)<min(.0007*t,.045)+.0004) return vec2(t,r.y); t+=r.x; if(t>NEAR) break; }
  for(int i=0;i<260;i++){ vec3 p=ro+rd*t; if(p.y>2600.) break; 
#if STYLE==2
    float d=p.y-hFar(p.xz,3);
#elif STYLE==1
    float d=p.y-hFar(p.xz,5);
#else
    float d=p.y-hFar(p.xz,8);
#endif
    if(d<.0006*t) return vec2(t,1.); t+=max(d*.42,.0008*t); if(t>17000.) break; }
  return vec2(-1.,0.);
}
float shadow(vec3 p,vec3 l,float tm){
  float t=.03; for(int i=0;i<90;i++){ float d=mapNear(p+l*t).x; if(d<.0015) return 0.; t+=max(d,.01); if(t>tm) break; } return 1.;
}
float shadowFar(vec3 p,vec3 l){ float t=20.; for(int i=0;i<60;i++){ vec3 q=p+l*t; float d=q.y-height(q.xz,5); if(d<0.) return 0.; t+=max(d*.5,18.); if(q.y>2200.||t>9000.) break; } return 1.; }
vec3 normalNear(vec3 p,float t){ float e=.0008*t+.0006; vec2 k=vec2(1,-1); return normalize(k.xyy*mapNear(p+k.xyy*e).x+k.yyx*mapNear(p+k.yyx*e).x+k.yxy*mapNear(p+k.yxy*e).x+k.xxx*mapNear(p+k.xxx*e).x); }
vec3 normalFar(vec3 p,float t){ float e=max(.0011*t,.4); int o=STYLE==0?10:(STYLE==1?5:3); return normalize(vec3(hFar(p.xz-vec2(e,0),o)-hFar(p.xz+vec2(e,0),o),2.*e,hFar(p.xz-vec2(0,e),o)-hFar(p.xz+vec2(0,e),o))); }

// ---------- sky ----------
vec3 sky(vec3 rd,bool disc){
  float e=max(rd.y,0.); float s=max(dot(rd,normalize(vec3(SUN.x,max(SUN.y,0.),SUN.z))),0.); vec3 c;
#if SCENE==0
  vec3 zen=vec3(.10,.19,.50),mid=vec3(.72,.34,.42),hor=vec3(1.55,.70,.28); float az=.35+.65*pow(s,2.);
  c=mix(mix(mid,hor,az),mid,smoothstep(0.,.17,e)); c=mix(c,zen,smoothstep(.06,.62,e)); c+=vec3(1.4,.55,.16)*pow(s,14.)*.45+vec3(2.2,1.0,.35)*pow(s,120.);
#elif SCENE==1
  vec3 zen=vec3(.25,.42,.72),mid=vec3(.86,.60,.58),hor=vec3(1.45,.88,.55); float az=.35+.65*pow(s,2.);
  c=mix(mix(mid,hor,az),mid,smoothstep(0.,.20,e)); c=mix(c,zen,smoothstep(.08,.6,e)); c+=vec3(1.2,.62,.30)*pow(s,12.)*.35+vec3(2.2,1.2,.6)*pow(s,120.);
#else
  vec3 zen=vec3(.012,.022,.068),mid=vec3(.055,.075,.19),hor=vec3(.55,.24,.17); float az=pow(s,2.5);
  c=mix(mix(vec3(.12,.11,.21),hor,az),mid,smoothstep(0.,.20,e)); c=mix(c,zen,smoothstep(.08,.6,e)); c+=vec3(.5,.17,.06)*pow(s,10.)*exp(-e*9.);
#endif
  // clouds
  vec2 uv=rd.xz/(e+.10); float n=fbm(uv*vec2(.55,1.5)+vec2(3.,float(SCENE)*7.)); n+=.35*(fbm(uv*2.3+n*1.5)-.5);
#if STYLE==1
  float cd=smoothstep(.56,.585,n)*.6+smoothstep(.66,.68,n)*.4;
#else
  float cd=smoothstep(.50,.80,n);
#endif
  cd*=smoothstep(.015,.12,e)*(SCENE==2?.55:.85);
#if SCENE==0
  vec3 cc=mix(vec3(.74,.36,.44),vec3(2.1,.92,.42),pow(s,3.));
#elif SCENE==1
  vec3 cc=mix(vec3(.98,.68,.68),vec3(2.0,1.2,.8),pow(s,3.));
#else
  vec3 cc=mix(vec3(.07,.07,.14),vec3(.50,.20,.16),pow(s,3.));
#endif
  c=mix(c,cc,cd*.75);
#if SCENE==2
  if(disc){ vec2 g=vec2(atan(rd.x,rd.z),asin(rd.y))*210.; vec4 h=hash4(g+500.); vec2 f=fract(g)-.5-(h.yz-.5)*.6; float st=step(.94,h.x)*exp(-dot(f,f)*70.)*pow(h.w,3.)*2.4; c+=st*vec3(1.,.93,.82)*(1.-cd)*smoothstep(.05,.3,e); }
#else
  if(disc&&dot(rd,SUN)>(STYLE==1?.99905:.99988)) c+=STYLE==1?vec3(3.,1.9,.9):vec3(40.,24.,11.)*(1.-cd*.8);
#endif
  return c;
}

// ---------- materials ----------
struct Mat{ vec3 a; float r; vec3 e; float sss; float sheen; };
Mat material(float id,vec3 p,inout vec3 n,float t){
  Mat m; m.a=vec3(.9,.925,.96); m.r=.6; m.e=vec3(0.); m.sss=.35; m.sheen=0.;
  bool toy=STYLE==2;
  if(id<1.5){
    if(t>=NEAR){ float L=length(p.xz); float hb=height(p.xz,STYLE==0?8:4); float ft=farTrees(p.xz,hb,L);
      if(ft>.4){ m.a=mix(vec3(.030,.050,.055),vec3(.55,.61,.70),.10+.35*noise(p.xz*.16)); m.sss=0.; 
      } else { float st=noise(vec2(p.y*.035+noise(p.xz*.004)*4.,dot(p.xz,vec2(.002)))); float rk=smoothstep(.66,.52,n.y+.16*(noise(p.xz*.012)-.5)+.10*(noise(p.xz*.05)-.5)); 
        if(STYLE==1) rk=smoothstep(.64,.62,n.y+.12*(noise(p.xz*.01)-.5));
        if(toy) rk*=.55;
        m.a=mix(m.a,mix(vec3(.13,.105,.11),vec3(.25,.20,.19),st),rk*smoothstep(-150.,50.,p.y)); m.sss*=1.-rk; }
#if SCENE==2
      if(p.y<-165.&&L<2400.){ vec2 g=p.xz/17.; vec4 h=hash4(g); float v=smoothstep(.50,.72,noise(p.xz/300.+1.5)); if(h.x<.30*v&&length(fract(g)-.3-.4*h.yz)<.15) m.e=vec3(1.,.52,.2)*9.*(.4+h.w); }
#endif
    }
  } else if(id<2.5){ mapNear(p); float s=STYLE==0?smoothstep(.00,.05,gTreeSnow):step(0.,gTreeSnow); float sn=s*(STYLE==0?smoothstep(-.35,.15,n.y):1.);
    vec3 g=mix(vec3(.028,.052,.040),vec3(.055,.078,.045),gTreeId); if(STYLE==1) g=mix(vec3(.05,.10,.11),vec3(.09,.15,.13),gTreeId); if(toy) g=mix(vec3(.07,.17,.13),vec3(.13,.24,.15),gTreeId); 
    m.a=mix(g,vec3(.88,.91,.95),sn); m.sss=.3*sn; m.sheen=(1.-sn)*(toy?.5:.15); m.r=.85; }
  else { vec3 q=leanR(toRider(p),LEAN); m.sss=0.; m.r=.75;
    if(id<3.5){ m.a=vec3(.60,.145,.045); if(q.y>1.21) m.a=vec3(.72,.42,.13); if(abs(q.y-1.205)<.018) m.a=vec3(.75,.66,.5); m.sheen=.15; }
    else if(id<4.5){ m.a=vec3(.072,.083,.115); m.sheen=.12; }
    else if(id<5.5) m.a=vec3(.62,.36,.25);
    else if(id<6.5){ m.a=vec3(.68,.55,.36); float y=(q.y-1.52); if(abs(y-(STYLE==2?.17:.09))<.014) m.a=vec3(.50,.09,.05); m.r=.95; m.sheen=.4; }
    else if(id<7.5){ float u=q.z; m.a=vec3(.045,.13,.16); if(sin(u*9.+q.x*8.)>.35) m.a=vec3(.78,.40,.10); if(q.y<.045) m.a=vec3(.70,.30,.09); m.r=.25; }
    else if(id<8.5){ m.a=vec3(.62,.07,.045); if(fract(q.z*7.)<.22&&q.z<-.1) m.a=vec3(.8,.62,.4); m.r=.95; m.sheen=.5; }
    else if(id<9.5){ float g=noise3(p*vec3(3,22,3)); m.a=mix(vec3(.13,.062,.030),vec3(.26,.135,.065),g); m.r=.8; }
    else if(id<10.5){ m.a=vec3(.88,.91,.95); m.sss=.3; }
#if SCENE==2
    else if(id<11.5){ int b=0; float md=1e9; for(int i=0;i<NCB;i++){ float d=length(p-CB[i]); if(d<md){md=d;b=i;} } vec3 w=p-CB[b]; w.xz=rot(CR[b])*w.xz; float fx=abs(w.z)>2.9?abs(abs(w.x)-1.35):abs(abs(w.z)-1.2); float yy=w.y>2.9?w.y-3.55:w.y-1.75; if(w.y>2.9) fx=abs(w.x);
      float fr=min(min(abs(fx),abs(yy)),min(abs(.50-fx),abs(.53-abs(yy)))); if(w.y>2.9) fr=min(min(abs(fx),abs(yy)),min(abs(.41-fx),abs(.39-abs(yy))));
      if(fr<.035) m.a=vec3(.12,.06,.03); else { m.a=vec3(.1); m.e=vec3(1.,.50,.17)*(4.2+2.5*noise(vec2(fx*4.,yy*3.+float(b)*9.)))*(1.-.35*smoothstep(-.1,.55,yy)); } }
#endif
    else if(id<12.5){ m.a=vec3(.2); m.e=vec3(1.,.50,.16)*(SCENE==2?15.:(SCENE==1?7.:9.)); }
    else if(id<13.5){ m.a=vec3(.05,.045,.045); m.r=.4; }
    else if(id<14.5){ m.a=vec3(.12,.075,.05); m.r=.7; }
    else if(id<15.5){ m.a=vec3(.16,.19,.12); m.sheen=.12; if(abs(q.z-.03)<.018) m.a=vec3(.40,.24,.11); }
    else if(id<16.5){ m.a=vec3(.52,.40,.24); m.r=.9; if(abs(abs(q.z-.03)-.09)<.012) m.a=vec3(.25,.12,.05); }
    else if(id<17.5){ m.a=vec3(.35,.12,.04); m.r=.12; }
    else if(id<18.5){ m.a=mix(vec3(.10,.052,.028),vec3(.19,.10,.055),noise3(p*vec3(14,3,14))); }
    else if(id<19.5){ m.a=vec3(.24,.17,.14)*(.6+.7*hash3(p*vec3(3.5,6,3.5))); }
    else if(id<20.5){ m.a=vec3(.28,.07,.035); }
    else { float k=hash(vec2(floor(p.z*1.2),p.x>0.?1.:0.)); m.a=vec3(.2); m.e=mix(vec3(1.,.46,.12),vec3(1.,.62,.28),k)*9.; }
    if(toy) m.a=pow(m.a,vec3(.82));
  }
  if(toy&&id<10.5){ float f=.5*noise3(p*vec3(70.))+.5*noise3(p*vec3(150.)); if(t<30.) m.a*=.80+.34*f; m.sheen+=.12; }
  return m;
}
vec3 cosDir(vec3 n){ float a=6.2831853*rnd(),u=2.*rnd()-1.; return normalize(n+vec3(sqrt(max(1.-u*u,0.))*vec2(cos(a),sin(a)),u)*.999); }
vec3 envApprox(vec3 n){ 
#if SCENE==0
  return mix(vec3(.36,.28,.38),vec3(.25,.28,.50),n.y*.5+.5);
#elif SCENE==1
  return mix(vec3(.55,.46,.48),vec3(.46,.52,.68),n.y*.5+.5);
#else
  return mix(vec3(.05,.045,.07),vec3(.030,.038,.085),n.y*.5+.5);
#endif
}
vec3 lampLight(vec3 p,vec3 n,float sss,bool sh){
  float W=0.; vec3 c=vec3(0.); vec3 lp=LP[0]; float wp=0.;
  for(int i=0;i<NL;i++){ vec3 d=LP[i]-p; float r2=dot(d,d)+.02; float nl=dot(n,d)/sqrt(r2); nl=mix(max(nl,0.),max((nl+.35)/1.35,0.),sss); float w=LC[i].x*nl/r2; if(w<=0.) continue; W+=w; if(rnd()*W<w){ lp=LP[i]; c=LC[i]/LC[i].x; } }
  if(W<=0.) return vec3(0.);
  if(sh){ vec3 a=lp+.07*(vec3(rnd(),rnd(),rnd())-.5); vec3 d=a-p; float L=length(d); if(shadow(p+n*.012,d/L,L-.26)<.5) return vec3(0.); }
  return c*W;
}
float glints(vec3 p,vec3 v,vec3 l,float t){
  float cs=exp2(floor(log2(max(t,1.)*.0016))); vec3 ic=floor(p/cs); float h=hash3(ic); if(h<.972) return 0.;
  vec3 f=normalize(vec3(hash3(ic+7.),hash3(ic+17.)*1.4+.15,hash3(ic+27.))*2.-vec3(1.,0.,1.)); vec3 H=normalize(v+l); return pow(max(dot(f,H),0.),240.)*60.;
}
vec3 shade(vec3 ro,vec3 rd,float t,float id){
  vec3 p=ro+rd*t; bool far=t>=NEAR; vec3 n=far?normalFar(p,t):normalNear(p,t); if(dot(n,rd)>0.) n=normalize(n-rd*dot(n,rd)*1.02);
  Mat m=material(id,p,n,t); vec3 v=-rd; vec3 c=m.e; vec3 po=p+n*(.006+.0008*t);
#if STYLE==1
  // gouache: two or three flat tones with a lively edge
  float br=noise3(p*(far?.02:2.6))*.6+noise3(p*(far?.07:9.))*.4-.5; vec3 amb=envApprox(n);
  float lit=0.;
  #if SCENE!=2
  float nl=dot(n,SUN); float sh=far?shadowFar(p+n*8.,SUN):shadow(po,normalize(SUN+.004*(vec3(rnd(),rnd(),rnd())-.5)),160.); lit=smoothstep(.0,.05,nl+br*.16-.03)*sh; float l2=smoothstep(.30,.34,nl+br*.16)*sh; 
  c+=m.a*(amb*(1.05+.35*step(.0,n.y-.6+br*.3))+SUNC*(.17*lit+.10*l2)); float rim=pow(1.-max(dot(n,v),0.),3.); if(id>1.5) c+=SUNC*.10*step(.45,rim+br*.2)*sh;
  #else
  vec3 L=lampLight(po,n,.4,!far); float q=L.x; float band=.05*smoothstep(.12,.15,q+br*.10)+.10*smoothstep(.45,.50,q+br*.25)+.20*smoothstep(1.2,1.3,q+br*.5)+.42*smoothstep(3.2,3.5,q+br*1.2)+.6*smoothstep(8.,8.6,q+br*3.); 
  c+=m.a*(amb*1.6+vec3(1.,.50,.19)*band*1.25);
  #endif
  return c;
#else
  // the sky and one bounce of light
  vec3 gd=cosDir(n); vec3 gi;
  if(far){ gi=sky(normalize(gd+vec3(0,.2,0)),false)*smoothstep(-.2,.3,gd.y)+envApprox(n)*.35*(1.-smoothstep(-.2,.3,gd.y)); }
  else { float gt=.02; vec2 r=vec2(1.,0.); bool hit=false; for(int i=0;i<46;i++){ r=mapNear(po+gd*gt); if(r.x<.004){hit=true;break;} gt+=r.x; if(gt>32.) break; }
    if(!hit){ gi=gd.y>-.02?sky(gd,false):envApprox(gd)*.7; }
    else { vec3 q=po+gd*gt; vec3 gn=normalNear(q,gt+2.); Mat g=material(r.y,q,gn,20.); gi=min(g.e,vec3(4.))+g.a*envApprox(gn)*.75; 
  #if SCENE!=2
      float nl=max(dot(gn,SUN),0.); if(nl>0.) gi+=g.a*SUNC/PI*nl*shadow(q+gn*.01,SUN,45.);
  #else
      gi+=g.a/PI*lampLight(q+gn*.02,gn,0.,false)*.6;
  #endif
    } }
  c+=m.a*gi;
#if SCENE!=2
  vec3 l=normalize(SUN+.011*(vec3(rnd(),rnd(),rnd())-.5)*2.); float nl=dot(n,l); float w=mix(max(nl,0.),max((nl+.28)/1.28,0.),m.sss);
  if(w>0.){ float sh=far?shadowFar(p+n*8.,l):shadow(po,l,170.); 
    if(sh>0.){ vec3 H=normalize(v+l); float nh=max(dot(n,H),0.),a=m.r*m.r,a2=a*a; float D=a2/(PI*pow(nh*nh*(a2-1.)+1.,2.)); float F=.03+.97*pow(1.-max(dot(v,H),0.),5.); 
      c+=SUNC*sh*(m.a/PI*w + D*F*.25*max(nl,0.)*(id==17.?3.:1.)); if(STYLE==0&&id<1.5&&t<60.) c+=SUNC*sh*glints(p,v,l,t)*max(nl,.05)*.5;
      float fr=pow(1.-max(dot(n,v),0.),3.); c+=SUNC*sh*m.sheen*fr*.35*sqrt(m.a); } }
#endif
  if(!far||SCENE==2){ vec3 L=lampLight(po,n,m.sss,!far); c+=m.a/PI*L*(1.); c+=m.sheen*L*.05; 
  #if SCENE==2
    if(STYLE==0&&id<1.5&&t<40.){ float b=1e9; vec3 l=vec3(0,1,0); for(int i=0;i<NLP;i++){ vec3 d=LP[i]-p; float r=dot(d,d); if(r<b){b=r;l=normalize(d);} } c+=L*glints(p,v,l,t)*.10; }
  #endif
  }
  if(id==17.){ vec3 rf=reflect(rd,n); c+=sky(vec3(rf.x,abs(rf.y),rf.z),false)*vec3(1.,.62,.36)*.55; }
  return c;
#endif
}

// ---------- air ----------
vec3 fogCol(vec3 rd){ vec3 f=normalize(vec3(rd.x,max(rd.y,.012),rd.z)); float s=max(dot(rd,SUN),0.);
#if SCENE==0
  return mix(vec3(.50,.36,.47),vec3(1.45,.68,.32),pow(s,5.))*.9;
#elif SCENE==1
  return mix(vec3(.72,.60,.65),vec3(1.5,.95,.66),pow(s,5.))*.9;
#else
  return mix(vec3(.050,.062,.150),vec3(.26,.13,.16),pow(s,4.));
#endif
}
float sprayD(vec3 p){ vec3 q=p-RP; q.y+=SLOPE*q.z; vec2 hd=vec2(sin(YAW),cos(YAW)); float a=-dot(q.xz,hd)+.15,b=dot(q.xz,vec2(hd.y,-hd.x)); float s=b*.80+a*.55; if(s<.02||s>3.4) return 0.; float along=a*.8-b*.55; 
  float cy=.62*s*(1.-s/3.7); float sp=.10+.24*s; float d2=sq((q.y-cy)/sp)+sq(along/(.34+.36*s)); float e=exp(-d2)*(1.-smoothstep(1.8,3.4,s)); if(e<.01) return 0.; vec3 w=vec3(q.x,q.y,q.z); vec3 ws=vec3(along*6.,s*2.6,(q.y-cy)*6.); float n=.5*fbm3(ws*1.4)+.5*fbm3(w*6.5+3.); float f=noise3(w*38.); 
  return max(e*1.75-(1.-n)*1.75,0.)*(.15+2.6*f*f*f)*11.*(SCENE==2?.55:1.); }
float smokeD(vec3 p,vec3 b){ vec3 q=p-b; if(q.y<0.||q.y>11.) return 0.; q.x-=.045*q.y*q.y+.25*sin(q.y*1.1); q.z-=.12*q.y; float r=.16+.15*q.y; float e=exp(-dot(q.xz,q.xz)/(r*r))*(1.-q.y/11.); return max(e-.55*fbm3(vec3(q.x,q.y*.6,q.z)*2.2),0.)*1.6; }
float cloudTop(vec2 p){ return -48.+30.*(fbm(p/420.)-.5)*2.+7.*noise(p/45.); }

vec3 trace(vec3 ro,vec3 rd){
  vec2 h=march(ro,rd); float t=h.x; vec3 c=t<0.?sky(rd,true):shade(ro,rd,t,h.y); float T=t<0.?20000.:t; float s=max(dot(rd,SUN),0.);
  // haze by height
  float hb=(SCENE==1?.00013:.000085)*(STYLE==1?1.25:1.); float k=.0021; float od=t<0.?0.:hb*T*(1.-exp(-min(rd.y*T,1500.)*k-0.))/(max(abs(rd.y*T*k),1e-4)*sign(rd.y+1e-9)); od=max(od,0.); if(t>0.) od+=smoothstep(500.,2600.,T)*max(1.-(ro.y+rd.y*T+230.)/260.,0.)*1.1; float fa=1.-exp(-od);
#if STYLE==1
  fa=floor(fa*9.+.5*rnd())/9.;
#endif
  c=mix(c,fogCol(rd),fa);
#if SCENE==1
  { // sea of clouds
    float yt=10.,yb=-140.; if(rd.y<-.0005){ float t0=max((yt-60.-ro.y)/rd.y,150.),t1=min(min((yb-ro.y)/rd.y,T),9000.); if(t1>t0){ float tr=1.; vec3 ac=vec3(0.); const int N=26; for(int i=0;i<N;i++){ float u0=(float(i)+rnd())/float(N); float a=t0*pow(t1/t0,u0); float ds=a*log(t1/t0)/float(N); vec3 p=ro+rd*a; float tp=cloudTop(p.xz); float d=smoothstep(0.,14.,tp-p.y); 
        #if STYLE==1
        d=step(3.,tp-p.y);
        #endif
        if(d>0.){ float al=1.-exp(-d*ds*.03); float dp=clamp((tp-p.y)/26.,0.,1.); float sl=clamp((tp-cloudTop(p.xz+SUN.xz*32.))/16.+.45,0.,1.); 
          #if STYLE==1
          sl=smoothstep(.45,.5,sl); 
          #endif
          vec3 cc=mix(vec3(.60,.56,.70),vec3(1.60,1.02,.76),sl*(1.-dp*.7)); cc=mix(cc,fogCol(rd),1.-exp(-a*.00022)); ac+=tr*al*cc; tr*=1.-al; } } c=c*tr+ac; } } }
#endif
  // sun rays
#if SCENE!=2
  { float D=min(T,SCENE==1?95.:60.); float a=rnd()*D; vec3 p=ro+rd*a; float g=.76; float ph=(1.-g*g)/(4.*PI*pow(1.+g*g-2.*g*s,1.5)); float sg=(SCENE==1?.0050:.0012)*(STYLE==2?.7:1.); c+=SUNC*ph*sg*D*shadow(p,SUN,120.); }
#endif
  // lamp halos
#if SCENE==2
  { float sg=STYLE==1?.0045:.0075; for(int i=0;i<NL;i++){ vec3 q=ro-LP[i]; float b=dot(rd,q),cc=dot(q,q); float si=1./sqrt(max(cc-b*b,.0016)); c+=LC[i]*sg*si*(atan((min(T,300.)+b)*si)-atan(b*si))*.17*exp(-.012*length(LP[i]-ro)); }
    for(int k=0;k<NCB;k+=2){ vec2 o=rot(-CR[k])*vec2(1.1,.9); vec3 b=CB[k]+vec3(o.x,6.1,o.y); vec3 m=b+vec3(2.,5.,1.); float tc=dot(m-ro,rd); if(length(ro+rd*tc-m)<7.){ float tr=1.; for(int i=0;i<16;i++){ float a=tc-7.+14.*(float(i)+rnd())/16.; if(a>T) break; tr*=exp(-smokeD(ro+rd*a,b)*.875*.55); } c=mix(vec3(.12,.095,.13)+vec3(.05,.02,.0),c,tr); } } }
#endif
  // snow plume
  { float tc=dot(RP+vec3(1.2,.3,-1.1)-ro,rd); float R=3.2; float t0=max(tc-R,0.),t1=min(tc+R,T); if(t1>t0&&length(ro+rd*tc-RP-vec3(1.2,.3,-1.1))<R){ float tr=1.; vec3 ac=vec3(0.); const int N=30; float ds=(t1-t0)/float(N); for(int i=0;i<N;i++){ vec3 p=ro+rd*(t0+(float(i)+rnd())*ds); float d=sprayD(p); if(d>0.){
          #if STYLE==1
          d=d>.62?22.:0.;
          #elif STYLE==2
          d*=1.5;
          #endif
          float al=1.-exp(-d*ds); vec3 L=envApprox(vec3(0,1,0))*1.1;
          #if STYLE==1
          L*=1.5; L+=SCENE==2?vec3(.42,.24,.13):SUNC*.10*step(.12,p.y-RP.y+SLOPE*p.z-.22*(p.x-RP.x));
          #endif
          #if SCENE!=2
          L+=SUNC*(.10+.42*pow(s,6.));
          #else
          for(int j=0;j<4;j++){ vec3 e=LP[j]-p; L+=LC[j]/(dot(e,e)+.4)*.22; } { vec3 e=LP[NL-1]-p; L+=LC[NL-1]/(dot(e,e)+.15)*.22; }
          #endif
          ac+=tr*al*L; tr*=1.-al; } } c=c*tr+ac; } }
  // snowflakes in the air
  { float am=SCENE==2?.62:(SCENE==1?.30:.24); if(STYLE==2) am*=.8; for(int i=0;i<11;i++){ float d=1.3*pow(1.36,float(i)); if(d>T) break; vec3 p=ro+rd*d/max(rd.z,.3); float cs=.42+.035*d; vec2 g=p.xy/cs+float(i)*17.3; vec4 r=hash4(g); if(r.x>am) continue; vec2 f=(fract(g)-.5-(r.yz-.5)*.7)*cs; float sz=.0045+.0055*r.w+.0007*d; if(STYLE!=0) sz*=1.6; float a=smoothstep(sz,sz*.45,length(f)); if(a<=0.) continue; vec3 L=envApprox(vec3(0,1,0))*(SCENE==2?4.:1.2);
      #if SCENE!=2
      L+=SUNC*(.12+.5*pow(s,8.));
      #else
      for(int j=0;j<NL;j++){ vec3 e=LP[j]-p; L+=LC[j]/(dot(e,e)+.3)*.16; }
      #endif
      c=mix(c,L,a*.75); } }
  return c;
}
void main(){
  ivec2 px=ivec2(gl_FragCoord.xy); S=hu(uint(px.x)+hu(uint(px.y)+hu(uint(uFrame)*7919u+13u))); rnd();
  RP=vec3(0.,baseH(vec2(0.))+.02,0.); initScene();
  vec2 j=vec2(rnd()+rnd(),rnd()+rnd())-1.; vec2 uv=(2.*(gl_FragCoord.xy+j*.75)-uRes)/uRes.y;
#if SCENE==0
  vec3 ro=vec3(-1.5,2.25,-6.3),ta=vec3(.50,1.12,0.); float f=2.1;
#elif SCENE==1
  vec3 ro=vec3(-1.25,2.0,-6.4),ta=vec3(.30,1.25,0.); float f=2.05;
#else
  vec3 ro=vec3(-1.05,2.3,-6.7),ta=vec3(.45,1.12,0.); float f=1.92;
#endif
#if STYLE==2
  ta.y-=.12; ro=ta+(ro-ta)*1.22+vec3(0,.95,0); f*=1.10; ta.y+=.32;
#endif
#ifdef CLOSE
  ta=vec3(0.,.85,0.); ro=ta+vec3(CLOSE)*2.6; f=2.4;
#endif
  ro+=vec3(0,RP.y,0); ta+=vec3(0,RP.y,0);
  vec3 ww=normalize(ta-ro),uu=normalize(cross(vec3(0.03,1,0),ww)),vv=cross(ww,uu); vec3 rd=normalize(uv.x*uu+uv.y*vv+f*ww);
  float fd=length(RP+vec3(0,.9,0)-ro); float ap=STYLE==2?.052:(STYLE==1?0.:.016); vec3 fp=ro+rd*fd/dot(rd,ww); float a=6.2831853*rnd(),r=ap*sqrt(rnd()); ro+=(uu*cos(a)+vv*sin(a))*r; rd=normalize(fp-ro);
#ifdef DBG
  vec2 hh=march(ro,rd); vec3 c=.5+.5*cos(hh.y*vec3(1.7,2.3,3.1)+hh.y);
#else
  vec3 c=trace(ro,rd);
#endif
  if(any(isnan(c))||any(isinf(c))) c=vec3(0.);
  outCol=vec4(min(c,vec3(SCENE==2?16.:30.)),1.);
}
