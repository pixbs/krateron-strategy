// air.js: the sky and the air around the planet, a piece of the last shader. The air is one thin shell: its edge catches the sun as a white line, and where the planet throws its shadow into it, it is blue.
(() => {
const Planet = globalThis.Planet;

/** air() gives the tone of an art pixel that shows nothing of the planet; ppu: art pixels per unit at the rim. It does not use height and where, because their last digits change while the planet turns. It measures
    in the frame of the camera (right, up, towards the viewer), where the rim and the sun stand still, and with rounded numbers. So no pixel of the air ever flickers. */
Planet.AIR = `
uniform mat4 uCam; uniform float uR; uniform vec3 uSun;
vec3 row(int i) { return vec3(uCam[0][i], uCam[1][i], uCam[2][i]); }
float even(float v) { return round(v*4096.)/4096.; }
/** Where the view through a pixel passes the planet: its height above the edge of the air and above the edge of the shadow. */
vec2 over(ivec2 p) {
  // the lens, read out of the matrix of the camera: focal length against the width and the height of the picture, shift of the picture
  float wide = even(length(row(0))), tall = wide*float(uSize.x)/float(uSize.y), shift = even(dot(row(1), row(3))); vec2 q = (vec2(p) + .5)/vec2(uSize)*2. - 1.;
  vec3 ray = normalize(vec3(q.x/wide, (q.y - shift)/tall, -1.)), eye = vec3(0., (shift*uCam[3].w - uCam[3].y)/tall, uCam[3].w), near = eye - ray*dot(eye, ray);
  float sun = dot(normalize(near), vec3(dot(row(0), uSun)/wide, (dot(row(1), uSun) - shift*dot(row(3), uSun))/tall, -dot(row(3), uSun)));
  float small = min(1., uR/98.), top = (2.7 + 4.6*sun)*mix(.45, 1., small);                                         // the air reaches 6 units above the ground towards the sun, 1 at night: one height all around would look like the rim of a coin
  float dark = mix(-3., top, min(1., (.2 - sun)*4.4));               // the shadow comes up from the edge of the sea just before sunset and soon fills the air
  return length(near) - uR - vec2(top, dark);
}
uint air(float height, vec3 where, ivec2 p, float ppu) {
  vec2 o = over(p); if (o.y < 0.) return SHADE;
  if (o.x <= 0. || o.x*ppu > 2. || (o.y - o.x)*ppu < 2.) return GLACIER;      // the line ends two pixels before the shadow
  return min(min(over(p + L).x, over(p + R).x), min(over(p + U).x, over(p + D).x)) <= 0. ? SNOW : GLACIER;      // it is one pixel wide: above the edge, with a neighbour that is not
}
`;
})();
