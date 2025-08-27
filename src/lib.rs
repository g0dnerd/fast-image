use std::ops::{Index, IndexMut};

use crate::ops::ImageOps;

pub mod ops;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rgb(pub [u8; 3]);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rgba(pub [u8; 4]);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Gray(pub u8);

pub trait Pixel: Clone + Copy + PartialEq + Default {
    const CHANNELS: usize;

    fn as_bytes(&self) -> &[u8];
    fn as_bytes_mut(&mut self) -> &mut [u8];
}

impl Pixel for Rgb {
    const CHANNELS: usize = 3;

    fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    fn as_bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl From<Rgb> for Rgba {
    fn from(rgb: Rgb) -> Self {
        Self([rgb.0[0], rgb.0[1], rgb.0[2], 255])
    }
}

impl From<Rgb> for Gray {
    fn from(rgb: Rgb) -> Self {
        let luma =
            (0.299 * rgb.0[0] as f32 + 0.587 * rgb.0[1] as f32 + 0.114 * rgb.0[2] as f32) as u8;
        Self(luma)
    }
}

impl Pixel for Rgba {
    const CHANNELS: usize = 4;

    fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    fn as_bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}

impl Pixel for Gray {
    const CHANNELS: usize = 1;

    fn as_bytes(&self) -> &[u8] {
        std::slice::from_ref(&self.0)
    }

    fn as_bytes_mut(&mut self) -> &mut [u8] {
        std::slice::from_mut(&mut self.0)
    }
}

pub struct Image<P: Pixel> {
    width: u16,
    height: u16,
    data: Vec<P>,
}

impl<P: Pixel> Image<P> {
    pub fn new(width: u16, height: u16) -> Self {
        let size = usize::from(width * height);
        Self {
            width,
            height,
            data: vec![P::default(); size],
        }
    }

    pub fn from_vec(width: u16, height: u16, data: Vec<P>) -> Option<Self> {
        let expected_len = usize::from(width * height);
        if data.len() != expected_len {
            None
        } else {
            Some(Self {
                width,
                height,
                data,
            })
        }
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn get_pixel(&self, x: u16, y: u16) -> Option<&P> {
        if x >= self.width || y >= self.height {
            None
        } else {
            let idx = usize::from(y * self.width + x);
            Some(&self.data[idx])
        }
    }

    pub fn get_pixel_mut(&mut self, x: u16, y: u16) -> Option<&mut P> {
        if x >= self.width || y >= self.height {
            None
        } else {
            let idx = usize::from(y * self.width + x);
            Some(&mut self.data[idx])
        }
    }

    pub fn pixels(&self) -> std::slice::Iter<'_, P> {
        self.data.iter()
    }

    pub fn pixels_mut(&mut self) -> std::slice::IterMut<'_, P> {
        self.data.iter_mut()
    }

    pub unsafe fn as_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                self.data.as_ptr() as *const u8,
                self.data.len() * P::CHANNELS,
            )
        }
    }

    pub unsafe fn as_bytes_mut(&mut self) -> &mut [u8] {
        unsafe {
            std::slice::from_raw_parts_mut(
                self.data.as_mut_ptr() as *mut u8,
                self.data.len() * P::CHANNELS,
            )
        }
    }

    pub fn view(&self, x: u16, y: u16, width: u16, height: u16) -> ImageView<P> {
        ImageView {
            image: self,
            x,
            y,
            width,
            height,
        }
    }
}

impl<P: Pixel> Index<(u16, u16)> for Image<P> {
    type Output = P;

    fn index(&self, (x, y): (u16, u16)) -> &Self::Output {
        assert!(x < self.width && y < self.height, "Index out of bounds");
        &self.data[usize::from(y * self.width + x)]
    }
}

impl<P: Pixel> IndexMut<(u16, u16)> for Image<P> {
    fn index_mut(&mut self, (x, y): (u16, u16)) -> &mut P {
        assert!(x < self.width && y < self.height, "Index out of bounds");
        &mut self.data[usize::from(y * self.width + x)]
    }
}

pub struct ImageView<'a, P: Pixel> {
    image: &'a Image<P>,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

impl<'a, P: Pixel> ImageView<'a, P> {
    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }
}

impl<'a, P: Pixel> Index<(u16, u16)> for ImageView<'a, P> {
    type Output = P;

    fn index(&self, (x, y): (u16, u16)) -> &Self::Output {
        assert!(x < self.width && y < self.height, "Index out of bounds");
        &self.image[(self.x + x, self.y + y)]
    }
}

impl<P: Pixel> ImageOps for Image<P> {
    fn resize(&self, new_width: u16, new_height: u16) -> Self {
        let mut result = Image::new(new_width, new_height);
        let x_ratio = f32::from(self.width) / f32::from(new_width);
        let y_ratio = f32::from(self.height) / f32::from(new_height);

        for y in 0..new_height {
            for x in 0..new_width {
                let src_x = (f32::from(x) * x_ratio) as u16;
                let src_y = (f32::from(y) * y_ratio) as u16;
                result[(x, y)] = self[(src_x.min(self.width - 1), src_y.min(self.height - 1))];
            }
        }
        result
    }
    fn rotate90(&self) -> Self {
        let mut result = Image::new(self.height, self.width);
        for y in 0..self.height {
            for x in 0..self.width {
                result[(self.height - 1 - y, x)] = self[(x, y)];
            }
        }
        result
    }

    fn flip_horizontal(&self) -> Self {
        let mut result = Image::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                result[(self.width - 1 - x, y)] = self[(x, y)];
            }
        }
        result
    }

    fn flip_vertical(&self) -> Self {
        let mut result = Image::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                result[(x, self.height - 1 - y)] = self[(x, y)];
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_rgb_image() {
        let img = Image::<Rgb>::new(100, 50);
        assert_eq!(img.width(), 100);
        assert_eq!(img.height(), 50);
        assert_eq!(img.len(), 100 * 50);
    }

    #[test]
    fn test_create_rgba_image() {
        let img = Image::<Rgba>::new(10, 20);
        assert_eq!(img.width(), 10);
        assert_eq!(img.height(), 20);
    }

    #[test]
    fn test_pixel_access() {
        let mut img = Image::<Rgb>::new(2, 2);
        let red = Rgb([255, 0, 0]);

        img[(0, 0)] = red;
        assert_eq!(img[(0, 0)], red);
        assert_eq!(img.get_pixel(0, 0), Some(&red));
        assert_eq!(img.get_pixel(5, 5), None);
    }

    #[test]
    fn test_from_raw_data() {
        let data = vec![
            Rgb([255, 0, 0]),
            Rgb([0, 255, 0]),
            Rgb([0, 0, 255]),
            Rgb([255, 255, 255]),
        ];
        let img = Image::from_vec(2, 2, data.clone());

        assert!(img.is_some());
        let img = img.unwrap();
        assert_eq!(img[(0, 0)], Rgb([255, 0, 0]));
        assert_eq!(img[(1, 1)], Rgb([255, 255, 255]));
    }

    #[test]
    fn test_invalid_dimensions() {
        let data = vec![Rgb([0, 0, 0]); 10];
        let img = Image::from_vec(3, 3, data); // 3x3 = 9, but we have 10
        assert!(img.is_none());
    }

    #[test]
    fn test_pixel_iteration() {
        let img = Image::<Rgb>::new(2, 2);
        let count = img.pixels().count();
        assert_eq!(count, 4);
    }

    #[test]
    fn test_mutable_pixel_iteration() {
        let mut img = Image::<Rgb>::new(2, 2);
        let white = Rgb([255, 255, 255]);

        for pixel in img.pixels_mut() {
            *pixel = white;
        }

        assert!(img.pixels().all(|&p| p == white));
    }

    #[test]
    fn test_subimage_view() {
        let mut img = Image::<Rgb>::new(4, 4);
        img[(1, 1)] = Rgb([255, 0, 0]);

        let view = img.view(1, 1, 2, 2);
        assert_eq!(view.width(), 2);
        assert_eq!(view.height(), 2);
        assert_eq!(view[(0, 0)], Rgb([255, 0, 0]));
    }

    #[test]
    fn test_pixel_format_conversion() {
        let rgb = Rgb([100, 150, 200]);
        let rgba: Rgba = rgb.into();
        assert_eq!(rgba.0, [100, 150, 200, 255]);

        let gray: Gray = rgb.into();
        // Luma conversion: 0.299*R + 0.587*G + 0.114*B
        let expected = (0.299 * 100.0 + 0.587 * 150.0 + 0.114 * 200.0) as u8;
        assert_eq!(gray.0, expected);
    }

    #[test]
    fn test_resize() {
        let mut img = Image::<Rgb>::new(2, 2);
        img[(0, 0)] = Rgb([255, 0, 0]);
        img[(1, 0)] = Rgb([0, 255, 0]);
        img[(0, 1)] = Rgb([0, 0, 255]);
        img[(1, 1)] = Rgb([255, 255, 255]);

        let resized = img.resize(4, 4);
        assert_eq!(resized.width(), 4);
        assert_eq!(resized.height(), 4);
        assert_eq!(resized[(0, 0)], Rgb([255, 0, 0]));
    }

    #[test]
    fn test_rotate90() {
        let mut img = Image::<Rgb>::new(2, 3);
        img[(0, 0)] = Rgb([1, 0, 0]);
        img[(1, 0)] = Rgb([2, 0, 0]);

        let rotated = img.rotate90();
        assert_eq!(rotated.width(), 3);
        assert_eq!(rotated.height(), 2);
        assert_eq!(rotated[(2, 0)], Rgb([1, 0, 0]));
        assert_eq!(rotated[(2, 1)], Rgb([2, 0, 0]));
    }

    #[test]
    fn test_flip_horizontal() {
        let mut img = Image::<Rgb>::new(3, 2);
        img[(0, 0)] = Rgb([1, 0, 0]);
        img[(2, 0)] = Rgb([3, 0, 0]);

        let flipped = img.flip_horizontal();
        assert_eq!(flipped[(2, 0)], Rgb([1, 0, 0]));
        assert_eq!(flipped[(0, 0)], Rgb([3, 0, 0]));
    }

    #[test]
    fn test_as_bytes() {
        let mut img = Image::<Rgb>::new(2, 1);
        img[(0, 0)] = Rgb([255, 128, 64]);
        img[(1, 0)] = Rgb([32, 16, 8]);

        let bytes = unsafe { img.as_bytes() };
        assert_eq!(bytes.len(), 6);
        assert_eq!(bytes[0], 255);
        assert_eq!(bytes[1], 128);
        assert_eq!(bytes[2], 64);
        assert_eq!(bytes[3], 32);
    }
}
