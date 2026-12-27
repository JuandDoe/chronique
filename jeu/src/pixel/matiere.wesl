// La matière de tout ce qui est modelé : lumière et ombres de Bevy, plus le vent, la neige, l'eau et les fenêtres.
// L'opacité ne sert pas à voir au travers : elle porte la hauteur, dont `ecran.wesl` tire les contours et les reflets.
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::apply_pbr_lighting,
    view_transformations::position_world_to_clip,
};

struct Matiere {
    // Nuit, neige, vent, genre (0 solide, 1 sol, 2 eau, 3 gens).
    ciel: vec4<f32>,
    // Celui qu'on suit : sa place, et le rayon où l'on voit à travers ce qui le cache.
    heros: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> m: Matiere;

fn hachage(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn bruit(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hachage(i), hachage(i + vec2(1.0, 0.0)), u.x), mix(hachage(i + vec2(0.0, 1.0)), hachage(i + vec2(1.0, 1.0)), u.x), u.y);
}
// Le temps avance par à-coups, comme une animation dessinée.
fn cran(n: f32) -> f32 { return floor(globals.time * n) / n; }

@vertex
fn vertex(brut: Vertex) -> VertexOutput {
    let v = decompress_vertex(brut, brut.instance_index);
    var out: VertexOutput;
    let monde = mesh_functions::get_world_from_local(brut.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(monde, vec4(v.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(v.normal, brut.instance_index);
@if(VERTEX_COLORS) {
    out.color = v.color;
    let souple = clamp(1.0 - v.color.a, 0.0, 1.0);
    if souple > 0.0 {
        let t = cran(9.0);
        let rafale = bruit(p.xz * 0.12 + vec2(-t * 0.9, t * 0.25));
        let k = souple * m.ciel.z * (rafale * rafale * 1.5 + 0.12 * sin(t * 3.0 + p.x * 1.7 + p.z));
        p = vec4(p.x + k, p.y - abs(k) * 0.15, p.z + k * 0.3, p.w);
    }
}
@if(VERTEX_UVS_A)
    out.uv = v.uv;
    out.world_position = p;
    out.position = position_world_to_clip(p.xyz);
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) devant: bool) -> FragmentOutput {
    let ici = in.world_position.xyz;
    let genre = m.ciel.w;
    var hauteur = ici.y + 1.0;
    // Ce qui cache celui qu'on suit s'ouvre en pointillé autour de lui.
    if genre < 0.5 && ici.y > 0.9 && m.heros.w > 0.0 {
        // Dans le plan de l'écran : `heros.w` vaut le cosinus sur le sinus de l'inclinaison.
        let d = vec2(ici.x - m.heros.x, (ici.z - m.heros.z) - (ici.y - 1.0) * m.heros.w);
        let r = length(d * vec2(1.0, 0.8));
        if ici.z > m.heros.z + 0.5 && r < 2.6 {
            let c = vec2<i32>(in.position.xy);
            if r < 1.7 || ((c.x + c.y) & 1) == 0 { discard; }
        }
    }
    var e = pbr_input_from_standard_material(in, devant);
    var eclat = 0.0;
@if(VERTEX_COLORS)
    eclat = max(in.color.a - 1.0, 0.0);
    // Du sol qu'on a peint sans opacité : trop lisse, la neige n'y tient pas.
    let lisse = genre > 0.5 && genre < 1.5 && e.material.base_color.a < 0.5;
    e.material.base_color.a = 1.0;
    let teinte = e.material.base_color.rgb;

    if genre > 1.5 && genre < 2.5 {
        // L'eau : trois tons en nappes, des rides, de l'écume au bord.
        let t = cran(7.0);
        let q = ici.xz + vec2(0.0, 0.0);
        let nappe = bruit(q * vec2(0.35, 0.8) + vec2(t * 0.22, t * 0.1)) * 0.6 + bruit(q * vec2(1.1, 2.6) - vec2(t * 0.45, t * -0.15)) * 0.4;
        var c = mix(vec3(0.010, 0.040, 0.055), vec3(0.030, 0.095, 0.110), step(0.45, nappe));
        c = mix(c, vec3(0.075, 0.180, 0.180), step(0.66, nappe));
        var bord = 0.0;
@if(VERTEX_COLORS)
        bord = in.color.r;
        let ecume = bord + 0.35 * (bruit(q * 1.8 + vec2(t * 0.5, 0.0)) - 0.5) + 0.05 * sin(t * 1.6);
        c = mix(c, vec3(0.13, 0.25, 0.22), step(0.62, ecume));
        c = mix(c, vec3(0.30, 0.42, 0.40), step(0.80, ecume));
        e.material.base_color = vec4(c, 1.0);
        hauteur = -1.0;
    } else if m.ciel.y > 0.0 && genre < 2.5 && !lisse {
        // La neige se pose sur ce qui regarde le ciel.
        let pose = smoothstep(0.35, 0.6, in.world_normal.y) * step(0.30 + 0.35 * step(genre, 0.5), bruit(ici.xz * 1.3) * 0.5 + bruit(ici.xz * 5.0) * 0.5 + 0.35);
        e.material.base_color = vec4(mix(teinte, vec3(0.19, 0.235, 0.335), pose * m.ciel.y), 1.0);
    }
    var c = apply_pbr_lighting(e).rgb;
    if eclat > 0.0 {
        // Jusqu'à 3, une fenêtre : elle s'allume le soir. Au-delà, un feu : il brûle toujours.
        let force = select(eclat * m.ciel.x, eclat, eclat > 3.0);
        let vacille = 0.92 + 0.08 * sin(cran(8.0) * 9.0 + ici.x * 3.0);
        c += teinte * force * vacille;
    }
    // La fumée laisse voir un pixel sur deux, et n'a pas de contour.
    if genre > 3.5 {
        let q = vec2<i32>(in.position.xy);
        if ((q.x + q.y) & 1) == 0 { discard; }
        hauteur = 99.0;
    }
    var out: FragmentOutput;
    out.color = vec4(c, hauteur);
    return out;
}
