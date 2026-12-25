//! O jogo rodando sem tela, um quadro por vez, com relógio e sorteio fixos.
use chrono::{DateTime, FixedOffset, Utc};
use ruffle_core::backend::locale::LocaleBackend;
use ruffle_core::backend::storage::MemoryStorageBackend;
use ruffle_core::events::{KeyDescriptor, KeyLocation, LogicalKey, MouseButton, PhysicalKey};
use ruffle_core::tag_utils::SwfMovieData;
use ruffle_core::tas::{self, Corpo};
use ruffle_core::{FloatDuration, LoadBehavior, Player, PlayerBuilder, PlayerEvent};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 40 quadros por segundo: 25 ms exatos por quadro.
pub const MS_POR_QUADRO: u32 = 25;

/// Data do jogo: começa num instante fixo e anda com o relógio falso. Também é a semente do sorteio.
struct Data(i64);
impl LocaleBackend for Data {
    fn get_current_date_time(&self) -> DateTime<Utc> {
        DateTime::from_timestamp_micros(self.0 + tas::relogio() as i64 * 1000).unwrap()
    }
    fn get_timezone(&self) -> FixedOffset {
        FixedOffset::east_opt(0).unwrap()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Acao {
    Mover(f64, f64),
    Clique(f64, f64),
    Espaco,
    Esquerda,
    Direita,
    R,
}

pub struct Jogo {
    pub pl: Arc<Mutex<Player>>,
    /// Quadros já rodados desde a abertura do jogo.
    pub quadro: u32,
    pub desenhar: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Estado {
    pub tela: String,
    pub partida: String,
    pub trabuco: String,
    pub quadro_fase: f64,
    pub mortos: f64,
    pub total: f64,
    pub tiros: f64,
}

impl Jogo {
    pub fn abrir(swf: &str, semente: i64) -> Jogo {
        tas::RELOGIO_MS.store(0, Ordering::Relaxed);
        let d = std::fs::read(swf).expect("swf");
        let movie = SwfMovieData::from_data(&d, "file:///a.swf".into(), None, None).expect("swf inválido");
        let pl = PlayerBuilder::new()
            .with_movie(movie)
            .with_renderer(crate::render::SemTela)
            .with_storage(Box::new(MemoryStorageBackend::default()))
            .with_locale(Data(1_000_000_000_000_000 + semente))
            .with_viewport_dimensions(800, 550, 1.0)
            .with_load_behavior(LoadBehavior::Blocking)
            .with_max_execution_duration(Duration::from_secs(100_000))
            .with_autoplay(true)
            .build();
        Jogo { pl, quadro: 0, desenhar: false }
    }

    pub fn agir(&mut self, a: Acao) {
        let mut p = self.pl.lock().unwrap();
        let tecla = |physical_key, logical_key| KeyDescriptor { physical_key, logical_key, key_location: KeyLocation::Standard };
        let mut aperta = |k: KeyDescriptor| {
            p.handle_event(PlayerEvent::KeyDown { key: k });
            p.handle_event(PlayerEvent::KeyUp { key: k });
        };
        use ruffle_core::events::NamedKey as N;
        match a {
            Acao::Mover(x, y) => {
                p.handle_event(PlayerEvent::MouseMove { x, y });
            }
            Acao::Clique(x, y) => {
                let button = MouseButton::Left;
                p.handle_event(PlayerEvent::MouseMove { x, y });
                p.handle_event(PlayerEvent::MouseDown { x, y, button, index: None });
                p.handle_event(PlayerEvent::MouseUp { x, y, button });
            }
            Acao::Espaco => aperta(tecla(PhysicalKey::Space, LogicalKey::Character(' '))),
            Acao::Esquerda => aperta(tecla(PhysicalKey::ArrowLeft, LogicalKey::Named(N::ArrowLeft))),
            Acao::Direita => aperta(tecla(PhysicalKey::ArrowRight, LogicalKey::Named(N::ArrowRight))),
            Acao::R => aperta(tecla(PhysicalKey::KeyR, LogicalKey::Character('r'))),
        }
    }

    /// Igual a `abrir`, mas desenhando de verdade (para gravar vídeo). Precisa de um Vulkan, mesmo em software.
    #[cfg(feature = "video")]
    pub fn abrir_video(swf: &str, semente: i64) -> Jogo {
        use ruffle_render_wgpu::backend::{WgpuRenderBackend, create_wgpu_instance, request_adapter_and_device};
        use ruffle_render_wgpu::{descriptors::Descriptors, target::TextureTarget, wgpu};
        tas::RELOGIO_MS.store(0, Ordering::Relaxed);
        let d = std::fs::read(swf).expect("swf");
        let movie = SwfMovieData::from_data(&d, "file:///a.swf".into(), None, None).expect("swf inválido");
        let instance = create_wgpu_instance(wgpu::Backends::VULKAN, wgpu::BackendOptions::default(), None);
        let (adapter, device, queue) =
            futures::executor::block_on(request_adapter_and_device(wgpu::Backends::VULKAN, &instance, None, wgpu::PowerPreference::None)).expect("sem placa de vídeo (instale mesa-vulkan-drivers)");
        let desc = std::sync::Arc::new(Descriptors::new(instance, adapter, device, queue));
        let alvo = TextureTarget::new(&desc.device, (800, 550)).expect("alvo");
        let pl = PlayerBuilder::new()
            .with_movie(movie)
            .with_renderer(WgpuRenderBackend::new(desc, alvo).expect("renderizador"))
            .with_storage(Box::new(MemoryStorageBackend::default()))
            .with_locale(Data(1_000_000_000_000_000 + semente))
            .with_viewport_dimensions(800, 550, 1.0)
            .with_load_behavior(LoadBehavior::Blocking)
            .with_max_execution_duration(Duration::from_secs(100_000))
            .with_autoplay(true)
            .build();
        Jogo { pl, quadro: 0, desenhar: true }
    }
    /// A imagem do quadro atual, 800x550, 4 bytes por ponto (RGBA).
    #[cfg(feature = "video")]
    pub fn foto(&self) -> Vec<u8> {
        use ruffle_render_wgpu::{backend::WgpuRenderBackend, target::TextureTarget};
        let mut p = self.pl.lock().unwrap();
        let r = <dyn std::any::Any>::downcast_mut::<WgpuRenderBackend<TextureTarget>>(p.renderer_mut()).unwrap();
        r.capture_frame().expect("captura").into_raw()
    }

    /// Roda um quadro inteiro. As ações dadas antes valem para este quadro.
    pub fn passo(&mut self) {
        let mut p = self.pl.lock().unwrap();
        self.quadro += 1;
        tas::RELOGIO_MS.store(self.quadro * MS_POR_QUADRO, Ordering::Relaxed);
        p.run_frame();
        p.update_timers(FloatDuration::from_millis(MS_POR_QUADRO as f64));
        p.audio_mut().tick();
        if self.desenhar {
            p.render();
        }
    }

    pub fn estado(&self) -> Estado {
        let mut p = self.pl.lock().unwrap();
        let [tela, partida, trabuco] =
            tas::textos(&mut p, ["fsm._curState", "game.fsm._curState", "game.trebuchet.fsm._curState"]);
        let [quadro_fase, mortos, total, tiros] =
            tas::numeros(&mut p, ["game.frame", "game.peopleKilled", "game.totalPeople", "game.shots"]);
        Estado { tela, partida, trabuco, quadro_fase, mortos, total, tiros }
    }

    /// Retângulo na tela de um botão ou figura: [x0, y0, x1, y1, visível]. Ex.: "game.hud.map_btn".
    pub fn retangulo(&self, c: &str) -> Option<[f64; 5]> {
        tas::retangulo(&mut self.pl.lock().unwrap(), c)
    }

    /// Estado do sorteio (Math.random). 0 = ainda não usado.
    pub fn sorteio(&self) -> u32 {
        *self.pl.lock().unwrap().tas_sorteio()
    }
    pub fn por_sorteio(&self, v: u32) {
        *self.pl.lock().unwrap().tas_sorteio() = v;
    }

    pub fn corpos(&self) -> Vec<Corpo> {
        tas::corpos(&mut self.pl.lock().unwrap())
    }
}

/// Impressão digital (FNV) de todos os bits de posição, ângulo e velocidade.
pub fn digital(cs: &[Corpo]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for c in cs {
        for v in [c.x, c.y, c.a, c.vx, c.vy, c.w, c.id as f64, c.dorme as u8 as f64] {
            for b in v.to_bits().to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100000001b3);
            }
        }
    }
    h
}
