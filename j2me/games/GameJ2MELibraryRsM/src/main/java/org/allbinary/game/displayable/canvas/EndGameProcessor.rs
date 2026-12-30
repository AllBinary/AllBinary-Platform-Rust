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
use crate::org::allbinary::canvas::Processor::Processor;
use crate::org::allbinary::game::score::HighScores::HighScores;
use crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBase;
use crate::org::allbinary::game::score::NullHighScoresSingletonFactory::NullHighScoresSingletonFactory;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::java::lang::Exception::*;
use super::AllBinaryGameCanvas::AllBinaryGameCanvas;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct EndGameProcessor {
    pub base: Processor,
    pub gameStateFactory: Option<Rc<RefCell<GameStateFactory>>>,
    pub gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>,
    pub WAIT: i64,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of EndGameProcessor
impl crate::java::lang::JavaCycles::JavaTrace for EndGameProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameStateFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameCanvas, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameStateFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameCanvas);
    }
}


impl EndGameProcessor {
    

    pub fn new_struct(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: Processor::new_struct(),
            gameStateFactory: None,
            gameCanvas: None,
            WAIT: 0_i64,
        };
        this.gameStateFactory = GameStateFactory::getInstance();
        this.WAIT = 5000_i64;
        this.gameCanvas = gameCanvas.clone();
        this
    }

    pub fn new(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(gameCanvas)))))
    }
    

    // throws Exception
    pub fn process(&mut self) {
        if jcall!(self.gameCanvas).isHighScoreSubmitted() {
            if jcall!(jcall!(self.gameCanvas).getGameStateTimeHelper()).isElapsedTNT(self.WAIT.clone()) {
                if match (&jcall!(self.gameCanvas).getGameState(), &({ let java_field = jcall!(self.gameStateFactory).SHOW_END_RESULT_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    let mut highScoresBase: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>>> = (({ let java_field = jcall!(self.gameCanvas).as_AllBinaryGameCanvas_mut().highScoresHelper.clone(); java_field })).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::score::HighScoresHelperBase::HighScoresHelperBaseDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                    let mut highScores: Option<Rc<RefCell<dyn crate::org::allbinary::game::score::HighScores::HighScoresDyn>>> = jcall!(highScoresBase).getSelectedHighScores();
                    if !match (&highScores, &NullHighScoresSingletonFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        jcall!(highScoresBase).selectHighScores();
                        jcall!(jcall!(self.gameCanvas).getRealHighScoresPaintable()).setHighScores(highScores.clone());
                        jcall!(self.gameCanvas).setGameState(({ let java_field = jcall!(self.gameStateFactory).SHOW_HIGH_SCORE_GAME_STATE.clone(); java_field }).clone());
                        { let java_receiver = self.gameCanvas.clone(); let java_arguments = ({ let java_argument = jcall!(self.gameCanvas).getRealHighScoresPaintable().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>); java_argument },); jcall!(java_receiver).setHighScoresPaintable(java_arguments.0); };
                    }
                } else if match (&jcall!(self.gameCanvas).getGameState(), &({ let java_field = jcall!(self.gameStateFactory).SHOW_HIGH_SCORE_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    jcall!(self.gameCanvas).setGameState(({ let java_field = jcall!(self.gameStateFactory).SHOW_END_RESULT_GAME_STATE.clone(); java_field }).clone());
                    { let java_receiver = self.gameCanvas.clone(); let java_arguments = ({ let java_argument = NullPaintable::getInstance(); java_argument },); jcall!(java_receiver).setHighScoresPaintable(java_arguments.0); };
                }
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " EndGameProcessor Processor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " EndGameProcessor Processor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Processor::default_struct(),
            gameStateFactory: None,
            gameCanvas: None,
            WAIT: 0_i64,
        }
    }
}
impl std::ops::Deref for EndGameProcessor {
    type Target = Processor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for EndGameProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::canvas::Processor::ProcessorDyn for EndGameProcessor {
    fn as_Processor(&self) -> &crate::org::allbinary::canvas::Processor::Processor { &self.base }
    fn as_Processor_mut(&mut self) -> &mut crate::org::allbinary::canvas::Processor::Processor { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}


