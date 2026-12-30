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
use crate::org::allbinary::graphics::displayable::GameTickDisplayInfoSingleton::GameTickDisplayInfoSingleton;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::time::GameTickTimeDelayHelper::GameTickTimeDelayHelper;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::java::lang::Exception::*;
use super::GameRunnable::GameRunnable;
use super::AllBinaryGameCanvas::AllBinaryGameCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct GameFrameRunnable {
    pub base: GameRunnable,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub gameTickDisplayInfoSingleton: Option<Rc<RefCell<GameTickDisplayInfoSingleton>>>,
    pub allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>,
    pub gameTickTimeDelayHelper: Option<Rc<RefCell<GameTickTimeDelayHelper>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameFrameRunnable
impl crate::java::lang::JavaCycles::JavaTrace for GameFrameRunnable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickDisplayInfoSingleton, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.allBinaryGameCanvas, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickTimeDelayHelper, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickDisplayInfoSingleton);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.allBinaryGameCanvas);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickTimeDelayHelper);
    }
}


impl GameFrameRunnable {
    

    pub fn new_struct(mut allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: GameRunnable::new_struct(),
            logUtil: None,
            gameTickDisplayInfoSingleton: None,
            allBinaryGameCanvas: None,
            gameTickTimeDelayHelper: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.gameTickDisplayInfoSingleton = GameTickDisplayInfoSingleton::getInstance();
        this.gameTickTimeDelayHelper = GameTickTimeDelayHelperFactory::getInstance();
        this.allBinaryGameCanvas = allBinaryGameCanvas.clone();
        this
    }

    pub fn new(mut allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(allBinaryGameCanvas))))
    }
    

    pub fn run(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut allBinaryGameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = self.allBinaryGameCanvas.clone();
            jcall!(jcall!(allBinaryGameCanvas).getLoopTimeHelperP()).setStartTime(jcall!(self.gameTickTimeDelayHelper).setStartTime());
            jcall!(self.gameTickDisplayInfoSingleton).update();
            jcall!(allBinaryGameCanvas).processGame();
            if !jcall!(allBinaryGameCanvas).isRunning() || jcall!(allBinaryGameCanvas).isPaused() {
                jcall!(allBinaryGameCanvas).notifyDonePainting();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(self.logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
}
impl std::ops::Deref for GameFrameRunnable {
    type Target = GameRunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for GameFrameRunnable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnableDyn for GameFrameRunnable {
    fn as_GameRunnable(&self) -> &crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnable { &self.base }
    fn as_GameRunnable_mut(&mut self) -> &mut crate::org::allbinary::game::displayable::canvas::GameRunnable::GameRunnable { &mut self.base }
}
impl crate::Runnable for GameFrameRunnable {
    fn run(&mut self) { Self::run(self) }
}


