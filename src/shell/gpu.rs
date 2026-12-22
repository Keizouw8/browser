use std::sync::Arc;
use egui_wgpu::wgpu;
use egui_winit::winit;
use winit::dpi::PhysicalSize;
use winit::window::{Window};

pub struct Gpu {
	surface: wgpu::Surface<'static>,
	device: wgpu::Device,
	queue: wgpu::Queue,
	surface_config: wgpu::SurfaceConfiguration,
	renderer: egui_wgpu::Renderer,
}

impl Gpu {
	pub async fn new(window: Arc<Window>) -> Self {
		let size = window.inner_size();
		let instance = wgpu::Instance::default();
		let surface = instance.create_surface(window).unwrap();
		let adapter = instance
			.request_adapter(&wgpu::RequestAdapterOptions {
				power_preference: wgpu::PowerPreference::default(),
				compatible_surface: Some(&surface),
				force_fallback_adapter: false,
				apply_limit_buckets: false
			})
			.await.unwrap();

		let (device, queue) = adapter
			.request_device(&wgpu::DeviceDescriptor::default())
			.await.unwrap();
		
		let caps = surface.get_capabilities(&adapter);
		let format = caps.formats.iter().copied()
			.find(|f| !f.is_srgb())
			.unwrap_or(caps.formats[0]);

		let surface_config = wgpu::SurfaceConfiguration {
			usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
			format,
			width: size.width.max(1),
			height: size.height.max(1),
			present_mode: wgpu::PresentMode::Fifo,
			alpha_mode: caps.alpha_modes[0],
			view_formats: vec![],
			desired_maximum_frame_latency: 2,
			color_space: wgpu::SurfaceColorSpace::Auto
		};
		
		surface.configure(&device, &surface_config);
		let renderer = egui_wgpu::Renderer::new(&device, format, egui_wgpu::RendererOptions::default());

		Self {
			surface,
			device,
			queue,
			surface_config,
			renderer
		}
	}

	pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
		if new_size.width > 0 && new_size.height > 0 {
			self.surface_config.width = new_size.width;
			self.surface_config.height = new_size.height;
			self.surface.configure(&self.device, &self.surface_config);
		}
	}

	pub fn render(&mut self, window: &Window, paint_jobs: &[egui::ClippedPrimitive], mut textures_delta: egui::TexturesDelta, pixels_per_point: f32) {
		for (id, image_deltas) in textures_delta.set.drain() {
			for image_delta in image_deltas {
				self.renderer.update_texture(&self.device, &self.queue, id, &image_delta);
			}
		}

		let screen_descriptor = egui_wgpu::ScreenDescriptor {
			size_in_pixels: [self.surface_config.width, self.surface_config.height],
			pixels_per_point
		};

		let mut reconfigure_after = false;
		let output_frame = match self.surface.get_current_texture() {
			wgpu::CurrentSurfaceTexture::Success(frame) => Some(frame),
			wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
				reconfigure_after = true;
				Some(frame)
			}
			wgpu::CurrentSurfaceTexture::Outdated => {
				self.surface.configure(&self.device, &self.surface_config);
				None
			}
			wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => None,
			wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Validation => None
		};

		if let Some(output_frame) = output_frame {
			let view = output_frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
			let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("egui encoder") });
			let mut cmd_buffers = self.renderer.update_buffers(&self.device, &self.queue, &mut encoder, paint_jobs, &screen_descriptor);
		
			{
				let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
					label: Some("egui render pass"),
					color_attachments: &[Some(wgpu::RenderPassColorAttachment {
						view: &view,
						depth_slice: None,
						resolve_target: None,
						ops: wgpu::Operations {
							load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
							store: wgpu::StoreOp::Store,
						},
					})],
					depth_stencil_attachment: None,
					timestamp_writes: None,
					occlusion_query_set: None,
					multiview_mask: None,
				});
		
				self.renderer.render(&mut render_pass.forget_lifetime(), paint_jobs, &screen_descriptor);
			}
		
			cmd_buffers.push(encoder.finish());
			self.queue.submit(cmd_buffers);
			window.pre_present_notify();
			self.queue.present(output_frame);
			
			if reconfigure_after { self.surface.configure(&self.device, &self.surface_config); }
		}
		
		for id in textures_delta.free.drain() {
			self.renderer.free_texture(&id);
		}
	}
}
