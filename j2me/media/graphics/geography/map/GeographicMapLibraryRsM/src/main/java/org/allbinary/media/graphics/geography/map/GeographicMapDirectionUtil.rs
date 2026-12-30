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
// package org.allbinary.media.graphics.geography.map
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::direction::Direction::Direction;
use crate::org::allbinary::direction::DirectionFactory::DirectionFactory;
use crate::org::allbinary::graphics::CellPosition::CellPosition;
use crate::java::lang::Exception::*;
use super::GeographicMapCellPosition::GeographicMapCellPosition;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GeographicMapDirectionUtil {
    pub MESSAGE: String,
    pub ERROR: String,
    pub EQUAL: String,
}

pub static GeographicMapDirectionUtil_instance: crate::JavaStatic<Option<Rc<RefCell<GeographicMapDirectionUtil>>>> = crate::JavaStatic::new(|| GeographicMapDirectionUtil::new());

impl GeographicMapDirectionUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GeographicMapDirectionUtil>>> {
        return GeographicMapDirectionUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            MESSAGE: String::new(),
            ERROR: String::new(),
            EQUAL: String::new(),
        };
        this.MESSAGE = String::from("Cell Position should have been cached!!!");
        this.ERROR = String::from("Error: ");
        this.EQUAL = String::from(" == ");
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn getDirectionFromCellPositionToAdjacentCellPosition(&mut self, mut fromGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>, mut toGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<Direction>>> {
        let mut fromColumn: i32 = jcall!(fromGeographicMapCellPosition).getColumn();
        let mut fromRow: i32 = jcall!(fromGeographicMapCellPosition).getRow();
        let mut goColumn: i32 = jcall!(toGeographicMapCellPosition).getColumn();
        let mut goRow: i32 = jcall!(toGeographicMapCellPosition).getRow();
        let mut directionFactory: Option<Rc<RefCell<DirectionFactory>>> = DirectionFactory::getInstance();
        if fromColumn - 1 == goColumn {
            return ({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field }).clone();
        } else if fromColumn + 1 == goColumn {
            return ({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field }).clone();
        } else if fromRow - 1 == goRow {
            return ({ let java_field = jcall!(directionFactory).UP.clone(); java_field }).clone();
        } else if fromRow + 1 == goRow {
            return ({ let java_field = jcall!(directionFactory).DOWN.clone(); java_field }).clone();
        } else if match (&fromGeographicMapCellPosition, &toGeographicMapCellPosition) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return ({ let java_field = jcall!(directionFactory).NO_DIRECTION.clone(); java_field }).clone();
        } else if fromRow == goRow && fromColumn == goColumn {
            panic!("{:?}", format!("{}: {:?}", "Exception", (self.MESSAGE.clone())));
        }
        return ({ let java_field = jcall!(directionFactory).NOT_BORDERED_WITH.clone(); java_field }).clone();
    }
    

    // throws Exception
    pub fn getEightDirectionFromCellPositionToAdjacentCellPosition(&mut self, mut fromGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>, mut toGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<Direction>>> {
        let mut fromColumn: i32 = jcall!(fromGeographicMapCellPosition).getColumn();
        let mut fromRow: i32 = jcall!(fromGeographicMapCellPosition).getRow();
        let mut goColumn: i32 = jcall!(toGeographicMapCellPosition).getColumn();
        let mut goRow: i32 = jcall!(toGeographicMapCellPosition).getRow();
        let mut directionFactory: Option<Rc<RefCell<DirectionFactory>>> = DirectionFactory::getInstance();
        if fromRow == goRow {
            if fromColumn - 1 == goColumn {
                return ({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field }).clone();
            } else if fromColumn + 1 == goColumn {
                return ({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field }).clone();
            }
        } else if fromRow - 1 == goRow {
            if fromColumn == goColumn {
                return ({ let java_field = jcall!(directionFactory).UP.clone(); java_field }).clone();
            }
            if fromColumn - 1 == goColumn {
                return ({ let java_field = jcall!(directionFactory).UP_LEFT.clone(); java_field }).clone();
            } else if fromColumn + 1 == goColumn {
                return ({ let java_field = jcall!(directionFactory).UP_RIGHT.clone(); java_field }).clone();
            }
        } else if fromRow + 1 == goRow {
            if fromColumn == goColumn {
                return ({ let java_field = jcall!(directionFactory).DOWN.clone(); java_field }).clone();
            }
            if fromColumn - 1 == goColumn {
                return ({ let java_field = jcall!(directionFactory).DOWN_LEFT.clone(); java_field }).clone();
            } else if fromColumn + 1 == goColumn {
                return ({ let java_field = jcall!(directionFactory).DOWN_RIGHT.clone(); java_field }).clone();
            }
        } else if match (&fromGeographicMapCellPosition, &toGeographicMapCellPosition) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return ({ let java_field = jcall!(directionFactory).NO_DIRECTION.clone(); java_field }).clone();
        } else if fromRow == goRow && fromColumn == goColumn {
            panic!("{:?}", format!("{}: {:?}", "Exception", (self.MESSAGE.clone())));
        }
        return ({ let java_field = jcall!(directionFactory).NOT_BORDERED_WITH.clone(); java_field }).clone();
    }
    

    // throws Exception
    pub fn getDirectionFromCellPositionToCellPosition(&mut self, mut fromGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>, mut toGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<Direction>>> {
        let mut fromColumn: i32 = jcall!(fromGeographicMapCellPosition).getColumn();
        let mut fromRow: i32 = jcall!(fromGeographicMapCellPosition).getRow();
        let mut goColumn: i32 = jcall!(toGeographicMapCellPosition).getColumn();
        let mut goRow: i32 = jcall!(toGeographicMapCellPosition).getRow();
        let mut directionFactory: Option<Rc<RefCell<DirectionFactory>>> = DirectionFactory::getInstance();
        if fromColumn > goColumn {
            return ({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field }).clone();
        } else if fromColumn < goColumn {
            return ({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field }).clone();
        } else if fromRow > goRow {
            return ({ let java_field = jcall!(directionFactory).UP.clone(); java_field }).clone();
        } else if fromRow < goRow {
            return ({ let java_field = jcall!(directionFactory).DOWN.clone(); java_field }).clone();
        }
        let mut stringMaker: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut string: String = jcall!(stringMaker).append({ let java_argument = CellPosition::toStringCellPosition(fromGeographicMapCellPosition.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>)); java_argument }).append(String::from(" == ")).append({ let java_argument = CellPosition::toStringCellPosition(toGeographicMapCellPosition.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>)); java_argument }).toString();
        { let java_receiver = stringMaker.clone(); let java_arguments = (0, jcall!(stringMaker).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
        panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(stringMaker).append(String::from("Error: ")).append(string.clone()).toString(); java_argument })));
    }
    

    // throws Exception
    pub fn getEightDirectionFromCellPositionToCellPosition(&mut self, mut fromGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>, mut toGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<Direction>>> {
        let mut fromColumn: i32 = jcall!(fromGeographicMapCellPosition).getColumn();
        let mut fromRow: i32 = jcall!(fromGeographicMapCellPosition).getRow();
        let mut goColumn: i32 = jcall!(toGeographicMapCellPosition).getColumn();
        let mut goRow: i32 = jcall!(toGeographicMapCellPosition).getRow();
        let mut directionFactory: Option<Rc<RefCell<DirectionFactory>>> = DirectionFactory::getInstance();
        if match (&fromGeographicMapCellPosition, &toGeographicMapCellPosition) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return ({ let java_field = jcall!(directionFactory).NO_DIRECTION.clone(); java_field }).clone();
        } else if fromRow == goRow {
            if fromColumn > goColumn {
                return ({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field }).clone();
            } else if fromColumn < goColumn {
                return ({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field }).clone();
            }
        } else if fromRow > goRow {
            if fromColumn > goColumn {
                return ({ let java_field = jcall!(directionFactory).UP_LEFT.clone(); java_field }).clone();
            } else if fromColumn < goColumn {
                return ({ let java_field = jcall!(directionFactory).UP_RIGHT.clone(); java_field }).clone();
            } else if fromColumn == goColumn {
                return ({ let java_field = jcall!(directionFactory).UP.clone(); java_field }).clone();
            }
        } else if fromRow < goRow {
            if fromColumn > goColumn {
                return ({ let java_field = jcall!(directionFactory).DOWN_LEFT.clone(); java_field }).clone();
            } else if fromColumn < goColumn {
                return ({ let java_field = jcall!(directionFactory).DOWN_RIGHT.clone(); java_field }).clone();
            } else if fromColumn == goColumn {
                return ({ let java_field = jcall!(directionFactory).DOWN.clone(); java_field }).clone();
            }
        }
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(self.ERROR.clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = CellPosition::toStringCellPosition(fromGeographicMapCellPosition.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>)); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(self.EQUAL.clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = CellPosition::toStringCellPosition(toGeographicMapCellPosition.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>)); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(stringBuffer).toString(); java_argument })));
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            MESSAGE: String::new(),
            ERROR: String::new(),
            EQUAL: String::new(),
        }
    }
}

