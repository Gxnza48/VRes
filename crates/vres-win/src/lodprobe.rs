//! Prueba de LOD de texturas: dibuja con DirectX 11, en una placa elegida, una
//! textura cuyos niveles de mipmap tienen cada uno un color distinto, y lee
//! qué color salió. Si el driver fuerza un LOD bias positivo (texturas más
//! bajas, el efecto "potato"), aparece el color de un nivel más chico.
//!
//! Es un programa propio dibujando en memoria: no toca ningún juego.

use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_UNKNOWN, D3D_FEATURE_LEVEL_11_0, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
    ID3DBlob,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1};
use windows::core::{PCSTR, s};

/// Lado de la textura (nivel 0). Con 256 hay 9 niveles: 256, 128… 1.
const SIZE: u32 = 256;
const LEVELS: u32 = 9;

/// Color de cada nivel (RGB).
pub const PALETTE: [[u8; 3]; LEVELS as usize] = [
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 0],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
    [255, 128, 0],
    [128, 0, 255],
];

/// Filtro de la prueba (los juegos suelen usar trilineal o anisotrópico).
#[derive(Debug, Clone, Copy)]
pub enum ProbeFilter {
    Point,
    Trilinear,
    Anisotropic,
}

/// Una placa que se puede probar.
#[derive(Debug, Clone)]
pub struct ProbeAdapter {
    pub index: u32,
    pub name: String,
    pub vendor_id: u32,
}

/// Resultado de una prueba.
#[derive(Debug, Clone)]
pub struct LodSample {
    pub filter: ProbeFilter,
    /// Color leído en el centro.
    pub rgb: [u8; 3],
    /// Nivel cuyo color se parece más (0 = sin bias).
    pub level: u32,
}

const SHADER: &str = r#"
Texture2D tex : register(t0);
SamplerState smp : register(s0);
struct V { float4 pos : SV_Position; };
V vs(uint id : SV_VertexID) {
    V o;
    float2 p = float2((id << 1) & 2, id & 2);
    o.pos = float4(p * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}
float4 ps(V i) : SV_Target {
    return tex.Sample(smp, i.pos.xy / 256.0);
}
"#;

/// Placas de video del sistema (sin el adaptador por software).
pub fn adapters() -> Vec<ProbeAdapter> {
    let mut list = Vec::new();
    // SAFETY: fábrica DXGI y enumeración de adaptadores; todo es COM con conteo.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else {
            return list;
        };
        let mut index = 0;
        while let Ok(adapter) = factory.EnumAdapters1(index) {
            if let Ok(desc) = adapter.GetDesc1() {
                let name = String::from_utf16_lossy(&desc.Description)
                    .trim_end_matches('\0')
                    .to_string();
                // Flag 2 = DXGI_ADAPTER_FLAG_SOFTWARE (Microsoft Basic Render).
                if desc.Flags & 2 == 0 {
                    list.push(ProbeAdapter {
                        index,
                        name,
                        vendor_id: desc.VendorId,
                    });
                }
            }
            index += 1;
        }
    }
    list
}

fn compile(entry: PCSTR, target: PCSTR) -> Result<Vec<u8>, String> {
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    // SAFETY: compila un texto propio; los blobs se leen dentro de su tamaño.
    unsafe {
        let result = D3DCompile(
            SHADER.as_ptr().cast(),
            SHADER.len(),
            s!("lodprobe"),
            None,
            None,
            entry,
            target,
            0,
            0,
            &mut code,
            Some(&mut errors),
        );
        if let Err(error) = result {
            let detail = errors
                .map(|blob| {
                    let bytes = std::slice::from_raw_parts(
                        blob.GetBufferPointer().cast::<u8>(),
                        blob.GetBufferSize(),
                    );
                    String::from_utf8_lossy(bytes).into_owned()
                })
                .unwrap_or_default();
            return Err(format!("shader compile failed: {error} {detail}"));
        }
        let blob = code.ok_or("no shader code")?;
        Ok(
            std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize())
                .to_vec(),
        )
    }
}

fn nearest_level(rgb: [u8; 3]) -> u32 {
    let distance = |color: &[u8; 3]| -> i32 {
        (0..3)
            .map(|channel| (i32::from(color[channel]) - i32::from(rgb[channel])).pow(2))
            .sum()
    };
    PALETTE
        .iter()
        .enumerate()
        .min_by_key(|(_, color)| distance(color))
        .map_or(0, |(index, _)| index as u32)
}

/// Dibuja con cada filtro en la placa `adapter_index` y devuelve qué nivel salió.
pub fn run(adapter_index: u32) -> Result<Vec<LodSample>, String> {
    // SAFETY: recursos D3D11 propios, en memoria, liberados al salir (COM).
    // Los punteros que se pasan apuntan a datos vivos durante cada llamada.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(|error| error.to_string())?;
        let adapter: IDXGIAdapter1 = factory
            .EnumAdapters1(adapter_index)
            .map_err(|error| format!("adapter {adapter_index}: {error}"))?;

        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            Some(&[D3D_FEATURE_LEVEL_11_0]),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
        .map_err(|error| format!("D3D11CreateDevice: {error}"))?;
        let device = device.ok_or("no device")?;
        let context = context.ok_or("no context")?;

        // Textura con un color sólido por nivel.
        let pixels: Vec<Vec<u32>> = (0..LEVELS)
            .map(|level| {
                let side = (SIZE >> level).max(1);
                let [r, g, b] = PALETTE[level as usize];
                let rgba = u32::from_le_bytes([r, g, b, 255]);
                vec![rgba; (side * side) as usize]
            })
            .collect();
        let initial: Vec<D3D11_SUBRESOURCE_DATA> = pixels
            .iter()
            .enumerate()
            .map(|(level, data)| D3D11_SUBRESOURCE_DATA {
                pSysMem: data.as_ptr().cast(),
                SysMemPitch: (SIZE >> level).max(1) * 4,
                SysMemSlicePitch: 0,
            })
            .collect();
        let texture_desc = D3D11_TEXTURE2D_DESC {
            Width: SIZE,
            Height: SIZE,
            MipLevels: LEVELS,
            ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture: Option<ID3D11Texture2D> = None;
        device
            .CreateTexture2D(&texture_desc, Some(initial.as_ptr()), Some(&mut texture))
            .map_err(|error| format!("texture: {error}"))?;
        let texture = texture.ok_or("no texture")?;
        let mut view: Option<ID3D11ShaderResourceView> = None;
        device
            .CreateShaderResourceView(&texture, None, Some(&mut view))
            .map_err(|error| format!("srv: {error}"))?;

        // Destino de 256×256: un texel por píxel, o sea LOD 0 sin bias.
        let target_desc = D3D11_TEXTURE2D_DESC {
            MipLevels: 1,
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            ..texture_desc
        };
        let mut target: Option<ID3D11Texture2D> = None;
        device
            .CreateTexture2D(&target_desc, None, Some(&mut target))
            .map_err(|error| format!("target: {error}"))?;
        let target = target.ok_or("no target")?;
        let mut rtv: Option<ID3D11RenderTargetView> = None;
        device
            .CreateRenderTargetView(&target, None, Some(&mut rtv))
            .map_err(|error| format!("rtv: {error}"))?;
        let staging_desc = D3D11_TEXTURE2D_DESC {
            MipLevels: 1,
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..texture_desc
        };
        let mut staging: Option<ID3D11Texture2D> = None;
        device
            .CreateTexture2D(&staging_desc, None, Some(&mut staging))
            .map_err(|error| format!("staging: {error}"))?;
        let staging = staging.ok_or("no staging")?;

        let vs_code = compile(s!("vs"), s!("vs_5_0"))?;
        let ps_code = compile(s!("ps"), s!("ps_5_0"))?;
        let mut vs: Option<ID3D11VertexShader> = None;
        let mut ps: Option<ID3D11PixelShader> = None;
        device
            .CreateVertexShader(&vs_code, None, Some(&mut vs))
            .map_err(|error| format!("vs: {error}"))?;
        device
            .CreatePixelShader(&ps_code, None, Some(&mut ps))
            .map_err(|error| format!("ps: {error}"))?;

        let mut samples = Vec::new();
        for filter in [
            ProbeFilter::Point,
            ProbeFilter::Trilinear,
            ProbeFilter::Anisotropic,
        ] {
            let sampler_desc = D3D11_SAMPLER_DESC {
                Filter: match filter {
                    ProbeFilter::Point => D3D11_FILTER_MIN_MAG_MIP_POINT,
                    ProbeFilter::Trilinear => D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                    ProbeFilter::Anisotropic => D3D11_FILTER_ANISOTROPIC,
                },
                AddressU: D3D11_TEXTURE_ADDRESS_WRAP,
                AddressV: D3D11_TEXTURE_ADDRESS_WRAP,
                AddressW: D3D11_TEXTURE_ADDRESS_WRAP,
                MipLODBias: 0.0,
                MaxAnisotropy: 16,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                BorderColor: [0.0; 4],
                MinLOD: 0.0,
                MaxLOD: f32::MAX,
            };
            let mut sampler: Option<ID3D11SamplerState> = None;
            device
                .CreateSamplerState(&sampler_desc, Some(&mut sampler))
                .map_err(|error| format!("sampler: {error}"))?;

            context.OMSetRenderTargets(Some(&[rtv.clone()]), None);
            context.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: 0.0,
                TopLeftY: 0.0,
                Width: SIZE as f32,
                Height: SIZE as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            context.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.VSSetShader(vs.as_ref(), None);
            context.PSSetShader(ps.as_ref(), None);
            context.PSSetShaderResources(0, Some(&[view.clone()]));
            context.PSSetSamplers(0, Some(&[sampler]));
            context.Draw(3, 0);
            context.CopyResource(&staging, &target);

            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(|error| format!("map: {error}"))?;
            let row = (SIZE / 2) as usize;
            let offset = row * mapped.RowPitch as usize + (SIZE as usize / 2) * 4;
            let pixel = std::slice::from_raw_parts(mapped.pData.cast::<u8>().add(offset), 4);
            let rgb = [pixel[0], pixel[1], pixel[2]];
            context.Unmap(&staging, 0);
            samples.push(LodSample {
                filter,
                rgb,
                level: nearest_level(rgb),
            });
        }
        Ok(samples)
    }
}
