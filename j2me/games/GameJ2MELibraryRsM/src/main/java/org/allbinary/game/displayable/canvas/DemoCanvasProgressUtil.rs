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
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvas;
use crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvasFactory::ProgressCanvasFactory;
use crate::org::allbinary::graphics::paint::PaintableComposite::PaintableComposite;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use super::DemoCanvas::DemoCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DemoCanvasProgressUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DemoCanvasProgressUtil
impl crate::java::lang::JavaCycles::JavaTrace for DemoCanvasProgressUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl DemoCanvasProgressUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn showProgress(mut demoCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>>>) {
        DemoCanvasProgressUtil::showProgressOptionallyInTheBackground(demoCanvas.clone(), false);
    }
    

    pub fn showProgressOptionallyInTheBackground(mut demoCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::DemoCanvas::DemoCanvasDyn>>>, mut background: bool) {
        let mut progressCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::canvas::transition::progress::ProgressCanvas::ProgressCanvasDyn>>> = ProgressCanvasFactory::getInstance();
        jcall!(progressCanvas).startBackground(background.clone());
        let mut paintableArray: Vec<Option<Rc<RefCell<dyn PaintableInterface>>>> = vec![None; (2) as usize];
        paintableArray[(0) as usize] = progressCanvas.clone().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
        paintableArray[(1) as usize] = jcall!(demoCanvas).getDefaultPaintableInterface().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>);
        jcall!(demoCanvas).setDefaultPaintableInterface(PaintableComposite::new(paintableArray.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        { let java_receiver = demoCanvas.clone(); let java_arguments = (jcall!(demoCanvas).getDefaultPaintableInterface().map(|reference| reference as Rc<RefCell<dyn PaintableInterface>>),); jcall!(java_receiver).setPaintableInterface(java_arguments.0); };
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

