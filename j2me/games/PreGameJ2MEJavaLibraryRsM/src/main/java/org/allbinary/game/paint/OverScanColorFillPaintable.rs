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
// package org.allbinary.game.paint
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use super::ColorFillPaintable::ColorFillPaintable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OverScanColorFillPaintable {
    pub base: ColorFillPaintable,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OverScanColorFillPaintable
impl crate::java::lang::JavaCycles::JavaTrace for OverScanColorFillPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface for OverScanColorFillPaintable {
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintable::setBasicColorP(crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn::as_ColorFillBasePaintable_mut(self), p1) }
}
impl crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface for OverScanColorFillPaintable {
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintable::getBasicColorP(crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn::as_ColorFillBasePaintable_mut(self)) }
}

impl OverScanColorFillPaintable {
    

    pub fn new_struct(mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(basicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(basicColor.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut basicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(basicColor);
        this
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(graphics).setColor(self.colorP.clone());
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = -jcall!(graphics).getClipX(); java_argument }, { let java_argument = -jcall!(graphics).getClipY(); java_argument }, { let java_argument = ({ let java_value = jcall!(self.displayInfoSingleton).getLastWidth(); java_value }) + (jcall!(graphics).getClipX() * 2); java_argument }, ({ let java_value = jcall!(self.displayInfoSingleton).getLastHeight(); java_value }) + (jcall!(graphics).getClipY() * 2),); jcall!(java_receiver).fillRect(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::BasicColorCompositeSetterInterface::BasicColorCompositeSetterInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::color::ColorCompositeInterface::ColorCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " OverScanColorFillPaintable ColorFillPaintable ColorFillBasePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " OverScanColorFillPaintable ColorFillPaintable ColorFillBasePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " OverScanColorFillPaintable ColorFillPaintable ColorFillBasePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " OverScanColorFillPaintable ColorFillPaintable ColorFillBasePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ColorFillPaintable::default_struct(),
        }
    }
}
impl std::ops::Deref for OverScanColorFillPaintable {
    type Target = ColorFillPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OverScanColorFillPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn for OverScanColorFillPaintable {
    fn as_ColorFillBasePaintable(&self) -> &crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintable { &self.base.base }
    fn as_ColorFillBasePaintable_mut(&mut self) -> &mut crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintable { &mut self.base.base }
}
impl crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintableDyn for OverScanColorFillPaintable {
    fn as_ColorFillPaintable(&self) -> &crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintable { &self.base }
    fn as_ColorFillPaintable_mut(&mut self) -> &mut crate::org::allbinary::game::paint::ColorFillPaintable::ColorFillPaintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for OverScanColorFillPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base.base }
    fn setBasicColorP(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>>) { crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintable::setBasicColorP(crate::org::allbinary::game::paint::ColorFillBasePaintable::ColorFillBasePaintableDyn::as_ColorFillBasePaintable_mut(self), p1) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for OverScanColorFillPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


