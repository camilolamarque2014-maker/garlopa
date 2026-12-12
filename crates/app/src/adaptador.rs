//! Qué placa de video (adaptador de wgpu) usa la app.
//!
//! Igual que wgpu con «alto rendimiento» (primero la placa dedicada, después la integrada),
//! con una diferencia: entre los que dibujan con el procesador, Vulkan va último. lavapipe
//! (el Vulkan por software de Mesa, el que queda en un Linux sin driver de video, en WSL o
//! en una máquina virtual) dibuja mal las líneas: la grilla sale como bloques grises. El GL
//! de Mesa por software (llvmpipe) las dibuja bien.

use std::sync::Arc;

use eframe::egui_wgpu::{NativeAdapterSelectorMethod, WgpuConfiguration, WgpuSetup};

/// La configuración de wgpu con este criterio para elegir el adaptador.
pub fn configuracion() -> WgpuConfiguration {
    let mut configuracion = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(nueva) = &mut configuracion.wgpu_setup {
        let elegir: NativeAdapterSelectorMethod = Arc::new(elegir);
        nueva.native_adapter_selector = Some(elegir);
    }
    configuracion
}

fn elegir(
    adaptadores: &[wgpu::Adapter],
    superficie: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, String> {
    let infos: Vec<_> = adaptadores.iter().map(|a| a.get_info()).collect();
    let sirve: Vec<bool> = adaptadores
        .iter()
        .map(|a| superficie.is_none_or(|s| a.is_surface_supported(s)))
        .collect();
    let indice = mejor(&infos, &sirve).ok_or_else(|| {
        format!(
            "Ninguna placa de video sirve para dibujar en la ventana ({} encontradas).",
            adaptadores.len()
        )
    })?;
    log::info!(
        "Adaptador elegido: {} ({:?}, {:?})",
        infos[indice].name,
        infos[indice].backend,
        infos[indice].device_type
    );
    Ok(adaptadores[indice].clone())
}

/// El índice del mejor adaptador entre los que sirven. Ante un empate queda el primero,
/// en el orden en que los encontró wgpu (como hace wgpu).
fn mejor(infos: &[wgpu::AdapterInfo], sirve: &[bool]) -> Option<usize> {
    infos
        .iter()
        .enumerate()
        .filter(|(i, _)| sirve.get(*i).copied().unwrap_or(false))
        .min_by_key(|(_, info)| rango(info))
        .map(|(i, _)| i)
}

/// Menor es mejor.
fn rango(info: &wgpu::AdapterInfo) -> u8 {
    use wgpu::{Backend, DeviceType};
    match info.device_type {
        DeviceType::DiscreteGpu => 0,
        DeviceType::IntegratedGpu => 1,
        DeviceType::VirtualGpu => 2,
        DeviceType::Other => 3,
        DeviceType::Cpu if info.backend == Backend::Vulkan => 5,
        DeviceType::Cpu => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::{Backend, DeviceType};

    fn info(nombre: &str, backend: Backend, tipo: DeviceType) -> wgpu::AdapterInfo {
        wgpu::AdapterInfo {
            name: nombre.into(),
            backend,
            device_type: tipo,
            ..wgpu::AdapterInfo::new(DeviceType::Other, Backend::Noop)
        }
    }

    #[test]
    fn por_software_prefiere_gl_a_lavapipe() {
        // Lo que ofrece WSL (y un Linux sin driver): llvmpipe por Vulkan y por GL.
        let infos = [
            info("llvmpipe", Backend::Vulkan, DeviceType::Cpu),
            info("llvmpipe", Backend::Gl, DeviceType::Cpu),
        ];
        assert_eq!(mejor(&infos, &[true, true]), Some(1));
        // Si GL no sirve para la ventana, queda Vulkan.
        assert_eq!(mejor(&infos, &[true, false]), Some(0));
    }

    #[test]
    fn una_placa_de_verdad_gana_y_el_empate_respeta_el_orden() {
        let infos = [
            info("llvmpipe", Backend::Gl, DeviceType::Cpu),
            info("Intel UHD 620", Backend::Vulkan, DeviceType::IntegratedGpu),
            info("Intel UHD 620", Backend::Dx12, DeviceType::IntegratedGpu),
            info("RTX 2060", Backend::Vulkan, DeviceType::DiscreteGpu),
        ];
        assert_eq!(mejor(&infos, &[true, true, true, true]), Some(3));
        assert_eq!(mejor(&infos, &[true, true, true, false]), Some(1));
        assert_eq!(mejor(&infos, &[false, false, false, false]), None);
    }
}
