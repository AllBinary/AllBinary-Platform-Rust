//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.image.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::nio::ByteBuffer::ByteBuffer;
use crate::java::nio::ByteOrder::ByteOrder;
use crate::java::nio::FloatBuffer::FloatBuffer;
use crate::javax::microedition::khronos::opengles::GL::GL;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::graphics::opengles::OpenGLLogUtil::OpenGLLogUtil;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::opengles::GLUtil::GLUtil;
use crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory;
use crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactory;
use super::OpenGLESImage::OpenGLESImage;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

//This is not actually VBO impl
pub struct OpenGLESGL11VBOImage {
    pub base: OpenGLESImage,
    pub glUtil: Option<Rc<RefCell<GLUtil>>>,
    pub textureVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
    pub regionRectangleFloatArray: Vec<f32>,
    pub regionRectangleVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
    pub regionTextureRectangleFloatArray: Vec<f32>,
    pub regionTextureVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESGL11VBOImage
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESGL11VBOImage {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.glUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.textureVertexFloatBuffer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.regionRectangleVertexFloatBuffer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.regionTextureVertexFloatBuffer, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.glUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.textureVertexFloatBuffer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.regionRectangleVertexFloatBuffer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.regionTextureVertexFloatBuffer);
    }
}


impl OpenGLESGL11VBOImage {
    

    pub fn new_struct(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut bitmapFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn>>>, mut textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>) -> Self {
        let mut this = Self {
            base: OpenGLESImage::new_struct(image.clone(), bitmapFactory.clone(), textureFactory.clone()),
            glUtil: None,
            textureVertexFloatBuffer: None,
            regionRectangleFloatArray: Vec::new(),
            regionRectangleVertexFloatBuffer: None,
            regionTextureRectangleFloatArray: Vec::new(),
            regionTextureVertexFloatBuffer: None,
        };
        this.glUtil = GLUtil::getInstance();
        this.textureVertexFloatBuffer = jcall!(ByteBuffer::allocateDirect(4 * 4 * 2)).asFloatBuffer();
        this.regionRectangleFloatArray = vec![0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32];
        this.regionRectangleVertexFloatBuffer = jcall!(ByteBuffer::allocateDirect(4 * 4 * 3)).asFloatBuffer();
        this.regionTextureRectangleFloatArray = vec![0.0_f32; (8) as usize];
        this.regionTextureVertexFloatBuffer = jcall!(ByteBuffer::allocateDirect(4 * 4 * 2)).asFloatBuffer();
        // super(...) is in the struct literal above
        this.initVertices();
        { let java_receiver = this.regionRectangleVertexFloatBuffer.clone(); let java_arguments = (FloatBuffer::wrap(this.regionRectangleFloatArray.clone()),); jcall!(java_receiver).put(java_arguments.0); };
        { let java_receiver = this.regionTextureVertexFloatBuffer.clone(); let java_arguments = (FloatBuffer::wrap(this.regionTextureRectangleFloatArray.clone()),); jcall!(java_receiver).put(java_arguments.0); };
        this
    }

    pub fn new(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut bitmapFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn>>>, mut textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(image, bitmapFactory, textureFactory))))
    }
    

    pub fn initVertices(&mut self) {
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).rewind();
    }
    

    pub fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) {
        let mut gl10: Option<Rc<RefCell<dyn GL10>>> = (|| -> Option<Rc<RefCell<dyn GL10>>> { panic!("ClassCastException: a Rust dyn GL cannot be cast to dyn GL10") })();
        if { let java_arguments = (gl10.clone(),); self.base.initTexture(java_arguments.0) } {
            jcall!(self.textureFactory).load(gl10.clone(), crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone(), 0, None /* Java this: a &mut self method has no Rc of itself */, 0, true);
            jcall!(gl10).glDisable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
            jcall!(OpenGLLogUtil::getInstance()).logError2(gl10.clone(), None /* Java this: a &mut self method has no Rc of itself */);
        }
    }
    

    pub fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) {
        self.regionRectangleFloatArray[(0) as usize] = ((x) as f32).clone();
        self.regionRectangleFloatArray[(7) as usize] = ((viewHeight - y) as f32);
        self.regionRectangleFloatArray[(1) as usize] = self.regionRectangleFloatArray[(7) as usize] - height;
        self.regionRectangleFloatArray[(3) as usize] = ((x) as f32) + width;
        self.regionRectangleFloatArray[(4) as usize] = { let java_value = (self.regionRectangleFloatArray[(1) as usize]).clone(); java_value }.clone();
        self.regionRectangleFloatArray[(6) as usize] = ((x) as f32).clone();
        self.regionRectangleFloatArray[(9) as usize] = { let java_value = (self.regionRectangleFloatArray[(3) as usize]).clone(); java_value }.clone();
        self.regionRectangleFloatArray[(10) as usize] = { let java_value = (self.regionRectangleFloatArray[(7) as usize]).clone(); java_value }.clone();
        self.regionTextureRectangleFloatArray[(0) as usize] = x_src / ((self.getWidth()) as f32);
        self.regionTextureRectangleFloatArray[(1) as usize] = (y_src + height) / ((self.getHeight()) as f32);
        self.regionTextureRectangleFloatArray[(2) as usize] = (x_src + width) / ((self.getWidth()) as f32);
        self.regionTextureRectangleFloatArray[(3) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(1) as usize]).clone(); java_value }.clone();
        self.regionTextureRectangleFloatArray[(4) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(0) as usize]).clone(); java_value }.clone();
        self.regionTextureRectangleFloatArray[(5) as usize] = y_src / ((self.getHeight()) as f32);
        self.regionTextureRectangleFloatArray[(6) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(2) as usize]).clone(); java_value }.clone();
        self.regionTextureRectangleFloatArray[(7) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(5) as usize]).clone(); java_value }.clone();
        jcall!(self.glUtil).position(self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        jcall!(gl).glVertexPointer(3, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
        jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
        jcall!(gl).glEnable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
        jcall!(gl).glBindTexture(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).textureID.clone(); java_field }).clone());
        jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
        jcall!(self.glUtil).position(self.regionTextureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        jcall!(gl).glTexCoordPointer(2, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.regionTextureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
        jcall!(gl).glDrawArrays(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TRIANGLE_STRIP.with(Clone::clone).clone(), 0, 4);
        jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
        jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
        jcall!(gl).glDisable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
    }
    

    pub fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) {
        self.regionRectangleFloatArray[(0) as usize] = ((x) as f32).clone();
        self.regionRectangleFloatArray[(7) as usize] = (((jcall!(DisplayInfoSingleton::getInstance()).getLastHeight() - y)) as f32);
        self.regionRectangleFloatArray[(1) as usize] = self.regionRectangleFloatArray[(7) as usize] - ((self.getHeight()) as f32);
        self.regionRectangleFloatArray[(3) as usize] = (((x + self.getWidth())) as f32);
        self.regionRectangleFloatArray[(4) as usize] = { let java_value = (self.regionRectangleFloatArray[(1) as usize]).clone(); java_value }.clone();
        self.regionRectangleFloatArray[(6) as usize] = ((x) as f32).clone();
        self.regionRectangleFloatArray[(9) as usize] = { let java_value = (self.regionRectangleFloatArray[(3) as usize]).clone(); java_value }.clone();
        self.regionRectangleFloatArray[(10) as usize] = { let java_value = (self.regionRectangleFloatArray[(7) as usize]).clone(); java_value }.clone();
        jcall!(self.glUtil).position(self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        jcall!(gl).glVertexPointer(3, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
        jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
        jcall!(gl).glEnable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
        jcall!(gl).glBindTexture(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).textureID.clone(); java_field }).clone());
        jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
        jcall!(self.glUtil).position(self.textureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        jcall!(gl).glTexCoordPointer(2, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.textureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
        jcall!(gl).glDrawArrays(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TRIANGLE_STRIP.with(Clone::clone).clone(), 0, 4);
        jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
        jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
        jcall!(gl).glDisable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
    }
}
impl std::ops::Deref for OpenGLESGL11VBOImage {
    type Target = OpenGLESImage;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLESGL11VBOImage {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn for OpenGLESGL11VBOImage {
    fn as_OpenGLESImage(&self) -> &crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage { &self.base }
    fn as_OpenGLESImage_mut(&mut self) -> &mut crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage { &mut self.base }
    fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) { Self::drawRegion(self, gl, viewHeight, x_src, y_src, width, height, x, y, z) }
    fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) { Self::draw(self, gl, x, y, z) }
}
impl crate::javax::microedition::lcdui::Image::ImageDyn for OpenGLESGL11VBOImage {
    fn as_Image(&self) -> &crate::javax::microedition::lcdui::Image::Image { &self.base.base }
    fn as_Image_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Image::Image { &mut self.base.base }
    fn getType(&mut self) -> i32 { crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage::getType(crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn::as_OpenGLESImage_mut(self)) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for OpenGLESGL11VBOImage {
    fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) { Self::set(self, gl) }
}


