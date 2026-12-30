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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::javax::microedition::lcdui::Image::Image;
use crate::javax::microedition::lcdui::NullCanvas::NullCanvas;
use crate::javax::microedition::lcdui::NullImage::NullImage;
use crate::org::allbinary::graphics::Anchor::Anchor;
use crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas;
use crate::org::allbinary::graphics::paint::ProcessPaintable::ProcessPaintable;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;
use super::AllBinaryGameCanvas::AllBinaryGameCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BufferedGameCanvasPaintHelper {
    pub base: ProcessPaintable,
    pub gameCanvas: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>>,
    pub offScreenImage: Vec<Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>>,
    pub previousImage: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub drawCircularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub anchor: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BufferedGameCanvasPaintHelper
impl crate::java::lang::JavaCycles::JavaTrace for BufferedGameCanvasPaintHelper {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameCanvas, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.offScreenImage, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.previousImage, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.drawCircularIndexUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameCanvas);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.offScreenImage);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.previousImage);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.drawCircularIndexUtil);
    }
}

pub static BufferedGameCanvasPaintHelper_MAX_IMAGES: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 4);

impl BufferedGameCanvasPaintHelper {
    

    pub fn new_struct(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: ProcessPaintable::new_struct(),
            gameCanvas: None,
            offScreenImage: Vec::new(),
            previousImage: None,
            circularIndexUtil: None,
            drawCircularIndexUtil: None,
            anchor: 0,
        };
        this.gameCanvas = crate::javax::microedition::lcdui::NullCanvas::NullCanvas_NULL_CANVAS.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::lcdui::Canvas::CanvasDyn>>);
        this.offScreenImage = vec![None; (BufferedGameCanvasPaintHelper_MAX_IMAGES.with(Clone::clone)) as usize];
        this.previousImage = crate::javax::microedition::lcdui::NullImage::NullImage_NULL_IMAGE.with(Clone::clone).clone();
        this.circularIndexUtil = CircularIndexUtil::createInstance(BufferedGameCanvasPaintHelper_MAX_IMAGES.with(Clone::clone).clone());
        this.drawCircularIndexUtil = CircularIndexUtil::createInstanceAt(BufferedGameCanvasPaintHelper_MAX_IMAGES.with(Clone::clone) - 1, BufferedGameCanvasPaintHelper_MAX_IMAGES.with(Clone::clone).clone());
        this.anchor = unsafe { crate::org::allbinary::graphics::Anchor::Anchor_TOP_LEFT.clone() }.clone();
        panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("No Longer Used"))));
        this
    }

    pub fn new(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(gameCanvas))))
    }
    

    pub fn process(&mut self) {
        let mut myCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> = ((|| -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>> { panic!("ClassCastException: a Rust dyn Canvas cannot be cast to MyCanvas") })());
        jcall!(myCanvas).as_MyCanvas_mut().draw(jcall!(self.offScreenImage[(jcall!(self.circularIndexUtil).getIndex()) as usize]).getGraphics());
        jcall!(self.circularIndexUtil).next();
        jcall!(self.drawCircularIndexUtil).next();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        self.previousImage = { let java_value = (self.offScreenImage[(jcall!(self.drawCircularIndexUtil).getIndex()) as usize]).clone(); java_value }.clone();
        jcall!(graphics).drawImage(self.previousImage.clone(), 0, 0, self.anchor.clone());
    }
}
impl std::ops::Deref for BufferedGameCanvasPaintHelper {
    type Target = ProcessPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BufferedGameCanvasPaintHelper {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for BufferedGameCanvasPaintHelper {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base }
}
impl crate::org::allbinary::graphics::paint::ProcessPaintable::ProcessPaintableDyn for BufferedGameCanvasPaintHelper {
    fn as_ProcessPaintable(&self) -> &crate::org::allbinary::graphics::paint::ProcessPaintable::ProcessPaintable { &self.base }
    fn as_ProcessPaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::ProcessPaintable::ProcessPaintable { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for BufferedGameCanvasPaintHelper {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


