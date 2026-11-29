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
// package org.allbinary.image.gui
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
// use crate::java::awt::image::BufferedImage::BufferedImage;
use crate::java::io::File::File;
use crate::java::util::Arrays::Arrays;
use crate::java::util::Comparator::Comparator;
// use crate::javax::imageio::ImageIO::ImageIO;
use crate::org::allbinary::gui::dialog::FileJDialog::FileJDialog;
use crate::org::allbinary::gui::dialog::FileJDialogListenerInterface::FileJDialogListenerInterface;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::media::image::ImageProcessorInput::ImageProcessorInput;
use crate::org::allbinary::media::image::ImageProcessorInputCompositeInterface::ImageProcessorInputCompositeInterface;
use crate::org::allbinary::media::image::analysis::ColorRange::ColorRange;
use crate::org::allbinary::media::image::analysis::ColorRangeInterface::ColorRangeInterface;
use crate::org::allbinary::media::image::analysis::ImageAnalysis::ImageAnalysis;
use crate::org::allbinary::media::image::analysis::ImageAnalysisResults::ImageAnalysisResults;
use crate::org::allbinary::string::CommonPhoneStrings::CommonPhoneStrings;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
// use crate::java::awt::Dimension::Dimension;
// use crate::java::awt::GridLayout::GridLayout;
// use crate::java::awt::event::ActionEvent::ActionEvent;
// use crate::java::awt::event::ActionListener::ActionListener;
// use crate::javax::swing::JButton::JButton;
// use crate::javax::swing::JDialog::JDialog;
// use crate::javax::swing::JFrame::JFrame;
// use crate::javax::swing::JLabel::JLabel;
// use crate::javax::swing::JMenu::JMenu;
// use crate::javax::swing::JMenuBar::JMenuBar;
// use crate::javax::swing::JMenuItem::JMenuItem;
// use crate::javax::swing::JPanel::JPanel;
// use crate::javax::swing::JTextField::JTextField;
// use crate::javax::swing::WindowConstants::WindowConstants;
use crate::java::lang::Exception::*;
use super::GroupLayout::GroupLayout;
use super::ImageUnifierJPanel::ImageUnifierJPanel;
use super::ImageAnalysisResultsJPanel::ImageAnalysisResultsJPanel;
use super::RotationSpriteImageJPanel::RotationSpriteImageJPanel;
use super::SpriteSplitterImageJPanel::SpriteSplitterImageJPanel;
use super::RotationImageJPanel::RotationImageJPanel;
use super::ResizeImageJPanel::ResizeImageJPanel;
use super::CreateIconImagesJPanel::CreateIconImagesJPanel;
use super::CanvasImageJPanel::CanvasImageJPanel;
use super::MirrorSpriteImageJPanel::MirrorSpriteImageJPanel;
use super::MirrorImageJPanel::MirrorImageJPanel;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ImageToolJFrame {
    pub base: JFrame,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub fileJDialog: Option<Rc<RefCell<FileJDialog>>>,
    pub imageProcessorInput: Option<Rc<RefCell<ImageProcessorInput>>>,
    pub analysisActionJDialog: Option<Rc<RefCell<JDialog>>>,
    pub analyzeJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub blueJLabel: Option<Rc<RefCell<JLabel>>>,
    pub colorRangeJLabel: Option<Rc<RefCell<JLabel>>>,
    pub createStripImageJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub fileJMenu: Option<Rc<RefCell<JMenu>>>,
    pub generateSpriteSplitterMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub generateRotationMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub generateMirrorSpriteMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub generateRotationSpriteJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub greenJLabel: Option<Rc<RefCell<JLabel>>>,
    pub jPanel1: Option<Rc<RefCell<JPanel>>>,
    pub mainJMenuBar: Option<Rc<RefCell<JMenuBar>>>,
    pub maxBlueJTextField: Option<Rc<RefCell<JTextField>>>,
    pub maxGreenJTextField: Option<Rc<RefCell<JTextField>>>,
    pub maxJLabel: Option<Rc<RefCell<JLabel>>>,
    pub maxRedJTextField: Option<Rc<RefCell<JTextField>>>,
    pub minBlueJTextField: Option<Rc<RefCell<JTextField>>>,
    pub minGreenJTextField: Option<Rc<RefCell<JTextField>>>,
    pub minJLabel: Option<Rc<RefCell<JLabel>>>,
    pub minRedJTextField: Option<Rc<RefCell<JTextField>>>,
    pub mirrorJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub okJButton: Option<Rc<RefCell<JButton>>>,
    pub openImageJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub processingJMenu: Option<Rc<RefCell<JMenu>>>,
    pub redJLabel: Option<Rc<RefCell<JLabel>>>,
    pub scaleImagesJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub canvasImagesJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub createIconImagesJMenuItem: Option<Rc<RefCell<JMenuItem>>>,
    pub titleJLabel: Option<Rc<RefCell<JLabel>>>,
}

pub static mut ImageToolJFrame_imageProcessorInputCompositeInterface: std::cell::LazyCell<Option<Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>>> = std::cell::LazyCell::new(|| None);
impl FileJDialogListenerInterface for ImageToolJFrame {
    fn onFiles(&mut self, mut files: Vec<Option<Rc<RefCell<File>>>>) { Self::onFiles(self, files) }
}

impl ImageToolJFrame {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: JFrame::new_struct(),
            logUtil: None,
            commonStrings: None,
            fileJDialog: None,
            imageProcessorInput: None,
            analysisActionJDialog: None,
            analyzeJMenuItem: None,
            blueJLabel: None,
            colorRangeJLabel: None,
            createStripImageJMenuItem: None,
            fileJMenu: None,
            generateSpriteSplitterMenuItem: None,
            generateRotationMenuItem: None,
            generateMirrorSpriteMenuItem: None,
            generateRotationSpriteJMenuItem: None,
            greenJLabel: None,
            jPanel1: None,
            mainJMenuBar: None,
            maxBlueJTextField: None,
            maxGreenJTextField: None,
            maxJLabel: None,
            maxRedJTextField: None,
            minBlueJTextField: None,
            minGreenJTextField: None,
            minJLabel: None,
            minRedJTextField: None,
            mirrorJMenuItem: None,
            okJButton: None,
            openImageJMenuItem: None,
            processingJMenu: None,
            redJLabel: None,
            scaleImagesJMenuItem: None,
            canvasImagesJMenuItem: None,
            createIconImagesJMenuItem: None,
            titleJLabel: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.initComponents();
        let mut commonPhoneStrings: Option<Rc<RefCell<CommonPhoneStrings>>> = CommonPhoneStrings::getInstance();
        this.setSize(640, 480);
        jcall!(this.getMaxRedJTextField()).setText(String::from("255"));
        jcall!(this.getMaxGreenJTextField()).setText(String::from("255"));
        jcall!(this.getMaxBlueJTextField()).setText(String::from("255"));
        jcall!(this.getMinRedJTextField()).setText(({ let java_field = jcall!(commonPhoneStrings).ZERO.clone(); java_field }).clone());
        jcall!(this.getMinGreenJTextField()).setText(({ let java_field = jcall!(commonPhoneStrings).ZERO.clone(); java_field }).clone());
        jcall!(this.getMinBlueJTextField()).setText(({ let java_field = jcall!(commonPhoneStrings).ZERO.clone(); java_field }).clone());
        this.fileJDialog = FileJDialog::new();
        jcall!(this.fileJDialog).addFinishedListener(this.clone().map(|reference| reference as Rc<RefCell<dyn FileJDialogListenerInterface>>));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn initComponents(&mut self) {
        self.analysisActionJDialog = JDialog::new();
        self.titleJLabel = JLabel::new();
        self.colorRangeJLabel = JLabel::new();
        self.redJLabel = JLabel::new();
        self.minJLabel = JLabel::new();
        self.maxJLabel = JLabel::new();
        self.greenJLabel = JLabel::new();
        self.blueJLabel = JLabel::new();
        self.minRedJTextField = JTextField::new();
        self.maxRedJTextField = JTextField::new();
        self.maxGreenJTextField = JTextField::new();
        self.minBlueJTextField = JTextField::new();
        self.maxBlueJTextField = JTextField::new();
        self.okJButton = JButton::new();
        self.minGreenJTextField = JTextField::new();
        self.jPanel1 = JPanel::new();
        self.mainJMenuBar = JMenuBar::new();
        self.fileJMenu = JMenu::new();
        self.openImageJMenuItem = JMenuItem::new();
        self.processingJMenu = JMenu::new();
        self.analyzeJMenuItem = JMenuItem::new();
        self.generateSpriteSplitterMenuItem = JMenuItem::new();
        self.generateRotationMenuItem = JMenuItem::new();
        self.generateMirrorSpriteMenuItem = JMenuItem::new();
        self.generateRotationSpriteJMenuItem = JMenuItem::new();
        self.createStripImageJMenuItem = JMenuItem::new();
        self.mirrorJMenuItem = JMenuItem::new();
        self.scaleImagesJMenuItem = JMenuItem::new();
        self.canvasImagesJMenuItem = JMenuItem::new();
        self.createIconImagesJMenuItem = JMenuItem::new();
        jcall!(self.analysisActionJDialog).setMinimumSize(Dimension::new(350, 250));
        jcall!(self.titleJLabel).setText(String::from("              Color At Action Options            "));
        jcall!(self.colorRangeJLabel).setText(String::from("Color Range"));
        jcall!(self.redJLabel).setText(String::from("Red:"));
        jcall!(self.minJLabel).setText(String::from("Minimum"));
        jcall!(self.maxJLabel).setText(String::from("Maximum"));
        jcall!(self.greenJLabel).setText(String::from("Green:"));
        jcall!(self.blueJLabel).setText(String::from("Blue:"));
        jcall!(self.okJButton).setText(String::from("OK"));
        jcall!(self.okJButton).addActionListener(ImageToolJFrameAnonymous15::new(self as *const Self as *mut Self, None));
        let mut analysisActionJDialogLayout: Option<Rc<RefCell<GroupLayout>>> = GroupLayout::new(jcall!(self.analysisActionJDialog).getContentPane());
        jcall!(jcall!(self.analysisActionJDialog).getContentPane()).setLayout(analysisActionJDialogLayout.clone());
        jcall!(analysisActionJDialogLayout).setHorizontalGroup(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createSequentialGroup()).addContainerGap()).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createSequentialGroup()).add(jcall!(jcall!(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(self.blueJLabel.clone())).add(self.greenJLabel.clone())).add(self.redJLabel.clone())).add(self.colorRangeJLabel.clone()))).add(29, 29, 29)).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), self.minJLabel.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), 58, i16::MAX.clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), false)).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), self.minBlueJTextField.clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), self.minGreenJTextField.clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), self.minRedJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), 42, i16::MAX.clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), self.okJButton.clone())))).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(analysisActionJDialogLayout).createSequentialGroup()).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), false)).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), self.maxRedJTextField.clone())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(analysisActionJDialogLayout).createSequentialGroup()).add(1, 1, 1)).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(self.maxBlueJTextField.clone())).add(self.maxGreenJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), 43, ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone()))))).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone(), 17, i16::MAX.clone()))).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone(), self.maxJLabel.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), 61, i16::MAX.clone()))).addContainerGap())).add(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone(), jcall!(jcall!(jcall!(analysisActionJDialogLayout).createSequentialGroup()).add(self.titleJLabel.clone())).add(25, 25, 25)))));
        jcall!(analysisActionJDialogLayout).setVerticalGroup(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).LEADING.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createSequentialGroup()).add(self.titleJLabel.clone())).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).BASELINE.clone(); java_field }).clone())).add(self.minJLabel.clone())).add(self.colorRangeJLabel.clone())).add(self.maxJLabel.clone()))).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone())).add(self.redJLabel.clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).BASELINE.clone(); java_field }).clone())).add(self.minRedJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).add(self.maxRedJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())))).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone())).add(self.greenJLabel.clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).BASELINE.clone(); java_field }).clone())).add(self.minGreenJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).add(self.maxGreenJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())))).addPreferredGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).LayoutStyle.clone(); java_field })).RELATED.clone(); java_field }).clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).TRAILING.clone(); java_field }).clone())).add(self.blueJLabel.clone())).add(jcall!(jcall!(jcall!(analysisActionJDialogLayout).createParallelGroup(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).BASELINE.clone(); java_field }).clone())).add(self.minBlueJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())).add(self.maxBlueJTextField.clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), ({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).PREFERRED_SIZE.clone(); java_field }).clone())))).add(16, 16, 16)).add(self.okJButton.clone())).addContainerGap(({ let java_field = jcall!(({ let java_field = jcall!(({ let java_field = jcall!(unsafe { org_jdesktop.clone() }).layout.clone(); java_field })).GroupLayout.clone(); java_field })).DEFAULT_SIZE.clone(); java_field }).clone(), i16::MAX.clone())));
        { let java_arguments = (unsafe { crate::javax::swing::WindowConstants::WindowConstants_EXIT_ON_CLOSE.clone() }.clone(),); self.setDefaultCloseOperation(java_arguments.0) };
        jcall!(self.getContentPane()).setLayout(GridLayout::new(1, 0));
        jcall!(self.jPanel1).setLayout(GridLayout::new(1, 0));
        jcall!(self.getContentPane()).add(self.jPanel1.clone());
        jcall!(self.fileJMenu).setText(String::from("File"));
        jcall!(self.fileJMenu).addActionListener(ImageToolJFrameAnonymous14::new(self as *const Self as *mut Self, None));
        jcall!(self.openImageJMenuItem).setText(String::from("Open"));
        jcall!(self.openImageJMenuItem).addActionListener(ImageToolJFrameAnonymous13::new(self as *const Self as *mut Self, None));
        jcall!(self.fileJMenu).add(self.openImageJMenuItem.clone());
        jcall!(self.mainJMenuBar).add(self.fileJMenu.clone());
        jcall!(self.processingJMenu).setText(String::from("Processing"));
        jcall!(self.processingJMenu).addActionListener(ImageToolJFrameAnonymous12::new(self as *const Self as *mut Self, None));
        jcall!(self.analyzeJMenuItem).setText(String::from("Image Analyze"));
        jcall!(self.analyzeJMenuItem).addActionListener(ImageToolJFrameAnonymous11::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.analyzeJMenuItem.clone());
        jcall!(self.generateMirrorSpriteMenuItem).setText(String::from("Mirror Sprite Generator"));
        jcall!(self.generateMirrorSpriteMenuItem).addActionListener(ImageToolJFrameAnonymous10::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.generateMirrorSpriteMenuItem.clone());
        jcall!(self.generateRotationSpriteJMenuItem).setText(String::from("Rotation Sprite Generator"));
        jcall!(self.generateRotationSpriteJMenuItem).addActionListener(ImageToolJFrameAnonymous9::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.generateRotationSpriteJMenuItem.clone());
        jcall!(self.generateSpriteSplitterMenuItem).setText(String::from("Sprite Splitter Generator"));
        jcall!(self.generateSpriteSplitterMenuItem).addActionListener(ImageToolJFrameAnonymous8::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.generateSpriteSplitterMenuItem.clone());
        jcall!(self.generateRotationMenuItem).setText(String::from("Rotate Image Generator"));
        jcall!(self.generateRotationMenuItem).addActionListener(ImageToolJFrameAnonymous7::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.generateRotationMenuItem.clone());
        jcall!(self.createStripImageJMenuItem).setText(String::from("Multi Image Unifier"));
        jcall!(self.createStripImageJMenuItem).addActionListener(ImageToolJFrameAnonymous6::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.createStripImageJMenuItem.clone());
        jcall!(self.mirrorJMenuItem).setText(String::from("Mirror Image(s)"));
        jcall!(self.mirrorJMenuItem).addActionListener(ImageToolJFrameAnonymous5::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.mirrorJMenuItem.clone());
        jcall!(self.scaleImagesJMenuItem).setText(String::from("Scale Image(s)"));
        jcall!(self.scaleImagesJMenuItem).addActionListener(ImageToolJFrameAnonymous4::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.scaleImagesJMenuItem.clone());
        jcall!(self.canvasImagesJMenuItem).setText(String::from("Canvas Image(s)"));
        jcall!(self.canvasImagesJMenuItem).addActionListener(ImageToolJFrameAnonymous3::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.canvasImagesJMenuItem.clone());
        jcall!(self.createIconImagesJMenuItem).setText(String::from("Create Icon Image(s)"));
        jcall!(self.createIconImagesJMenuItem).addActionListener(ImageToolJFrameAnonymous2::new(self as *const Self as *mut Self, None));
        jcall!(self.processingJMenu).add(self.createIconImagesJMenuItem.clone());
        jcall!(self.mainJMenuBar).add(self.processingJMenu.clone());
        { let java_arguments = (self.mainJMenuBar.clone(),); self.setJMenuBar(java_arguments.0) };
        self.pack();
    }
    

    pub fn createStripImageJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut imageUnifierJPanel: Option<Rc<RefCell<ImageUnifierJPanel>>> = ImageUnifierJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(imageUnifierJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = imageUnifierJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("createStripImageJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn okJButtonActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("okJButtonActionPerformed"));
            let mut imageAnalysisResultsArray: Vec<Option<Rc<RefCell<ImageAnalysisResults>>>> = jcall!(ImageAnalysis::getInstance()).process_BufferedImage_ColorRangeInterface({ let java_argument = jcall!(self.imageProcessorInput).getBufferedImageArray(); java_argument }, self.getColorRangeInterface());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(ImageAnalysisResultsJPanel::new(imageAnalysisResultsArray.clone()));
            jcall!(self.jPanel1).updateUI();
            jcall!(self.analysisActionJDialog).setVisible(false);
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = None };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("okJButtonActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn processingJMenuActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
    }
    

    pub fn openImageJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("openImageJMenuItemActionPerformed"));
            jcall!(self.fileJDialog).setVisible(true);
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("openImageJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn onFiles(&mut self, mut files: Vec<Option<Rc<RefCell<File>>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(format!("{}{}", format!("{}{}", String::from("Reading "), (files.len() as i32)), String::from(" files.")), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("onFiles"));
            Arrays::sort(files.clone(), ImageToolJFrameAnonymous1::new(self as *const Self as *mut Self, None));
            let mut bufferedImageArray: Vec<Option<Rc<RefCell<BufferedImage>>>> = vec![None; ((files.len() as i32)) as usize];
            for index in (0..(files.len() as i32)) {
                bufferedImageArray[(index) as usize] = ImageIO::read(files[(index) as usize].clone());
                if bufferedImageArray[(index) as usize].is_none() {
                    panic!("{:?}", format!("{}: {:?}", "Exception", (format!("{}{}", String::from("Unable to read file: "), jcall!(files[(index) as usize]).getPath()))));
                }
            }
            self.imageProcessorInput = ImageProcessorInput::new(files.clone(), bufferedImageArray.clone());
            jcall!(self.fileJDialog).setVisible(false);
            if unsafe { ImageToolJFrame_imageProcessorInputCompositeInterface.clone() }.is_some() {
                jcall!(unsafe { ImageToolJFrame_imageProcessorInputCompositeInterface.clone() }).setImageProcessorInput(self.imageProcessorInput.clone());
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("onFiles"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn fileJMenuActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
    }
    

    pub fn analyzeJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("analyzeJMenuItemActionPerformed"));
            jcall!(self.analysisActionJDialog).setVisible(true);
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("analyzeJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn generateRotationSpriteJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateRotationSpriteJMenuItemActionPerformed"));
            let mut spriteImageJPanel: Option<Rc<RefCell<RotationSpriteImageJPanel>>> = RotationSpriteImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(spriteImageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = spriteImageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateRotationSpriteJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn generateSpriteSplitterMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateRotationSpriteJMenuItemActionPerformed"));
            let mut imageJPanel: Option<Rc<RefCell<SpriteSplitterImageJPanel>>> = SpriteSplitterImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(imageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = imageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateRotationMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn generateRotationMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateRotationSpriteJMenuItemActionPerformed"));
            let mut rotationImageJPanel: Option<Rc<RefCell<RotationImageJPanel>>> = RotationImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(rotationImageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = rotationImageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateRotationMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn scaleImagesJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scaleImagesJMenuItemActionPerformed"));
            let mut resizeImageJPanel: Option<Rc<RefCell<ResizeImageJPanel>>> = ResizeImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(resizeImageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = resizeImageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scaleImagesJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn createIconsJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("createIconsJMenuItemActionPerformed"));
            let mut createIconImagesJPanel: Option<Rc<RefCell<CreateIconImagesJPanel>>> = CreateIconImagesJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(createIconImagesJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = createIconImagesJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scaleImagesJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn canvasImagesJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("canvasImagesJMenuItemActionPerformed"));
            let mut resizeImageJPanel: Option<Rc<RefCell<CanvasImageJPanel>>> = CanvasImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(resizeImageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = resizeImageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scaleImagesJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn generateMirrorSpriteMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateMirrorSpriteJMenuItemActionPerformed"));
            let mut spriteImageJPanel: Option<Rc<RefCell<MirrorSpriteImageJPanel>>> = MirrorSpriteImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(spriteImageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = spriteImageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateMirrorSpriteJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn mirrorJMenuItemActionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(String::from("Starting"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateMirrorJMenuItemActionPerformed"));
            let mut mirrorImageJPanel: Option<Rc<RefCell<MirrorImageJPanel>>> = MirrorImageJPanel::new(self.imageProcessorInput.clone());
            jcall!(self.jPanel1).removeAll();
            jcall!(self.jPanel1).add(mirrorImageJPanel.clone());
            jcall!(self.jPanel1).updateUI();
            unsafe { *ImageToolJFrame_imageProcessorInputCompositeInterface = mirrorImageJPanel.clone().map(|reference| reference as Rc<RefCell<dyn ImageProcessorInputCompositeInterface>>) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("generateMirrorJMenuItemActionPerformed"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getColorRangeInterface(&mut self) -> Option<Rc<RefCell<dyn ColorRangeInterface>>> {
        let mut colorRangeInterface: Option<Rc<RefCell<dyn ColorRangeInterface>>> = (ColorRange::new()).clone().map(|reference| reference as Rc<RefCell<dyn ColorRangeInterface>>);
        jcall!(colorRangeInterface).setMinRed({ let java_argument = ((Some(({ let java_argument = jcall!(self.getMinRedJTextField()).getText(); java_argument }) as i32)).unwrap() as i32); java_argument });
        jcall!(colorRangeInterface).setMaxRed({ let java_argument = ((Some(({ let java_argument = jcall!(self.getMaxRedJTextField()).getText(); java_argument }) as i32)).unwrap() as i32); java_argument });
        jcall!(colorRangeInterface).setMinGreen({ let java_argument = ((Some(({ let java_argument = jcall!(self.getMinGreenJTextField()).getText(); java_argument }) as i32)).unwrap() as i32); java_argument });
        jcall!(colorRangeInterface).setMaxGreen({ let java_argument = ((Some(({ let java_argument = jcall!(self.getMaxGreenJTextField()).getText(); java_argument }) as i32)).unwrap() as i32); java_argument });
        jcall!(colorRangeInterface).setMinBlue({ let java_argument = ((Some(({ let java_argument = jcall!(self.getMinBlueJTextField()).getText(); java_argument }) as i32)).unwrap() as i32); java_argument });
        jcall!(colorRangeInterface).setMaxBlue({ let java_argument = ((Some(({ let java_argument = jcall!(self.getMaxBlueJTextField()).getText(); java_argument }) as i32)).unwrap() as i32); java_argument });
        return colorRangeInterface.clone();
    }
    

    pub fn getMaxBlueJTextField(&mut self) -> Option<Rc<RefCell<JTextField>>> {
        return self.maxBlueJTextField.clone();
    }
    

    pub fn setMaxBlueJTextField(&mut self, mut maxBlueJTextField: Option<Rc<RefCell<JTextField>>>) {
        self.maxBlueJTextField = self.maxBlueJTextField.clone();
    }
    

    pub fn getMaxGreenJTextField(&mut self) -> Option<Rc<RefCell<JTextField>>> {
        return self.maxGreenJTextField.clone();
    }
    

    pub fn setMaxGreenJTextField(&mut self, mut maxGreenJTextField: Option<Rc<RefCell<JTextField>>>) {
        self.maxGreenJTextField = self.maxGreenJTextField.clone();
    }
    

    pub fn getMaxRedJTextField(&mut self) -> Option<Rc<RefCell<JTextField>>> {
        return self.maxRedJTextField.clone();
    }
    

    pub fn setMaxRedJTextField(&mut self, mut maxRedJTextField: Option<Rc<RefCell<JTextField>>>) {
        self.maxRedJTextField = self.maxRedJTextField.clone();
    }
    

    pub fn getMinBlueJTextField(&mut self) -> Option<Rc<RefCell<JTextField>>> {
        return self.minBlueJTextField.clone();
    }
    

    pub fn setMinBlueJTextField(&mut self, mut minBlueJTextField: Option<Rc<RefCell<JTextField>>>) {
        self.minBlueJTextField = self.minBlueJTextField.clone();
    }
    

    pub fn getMinGreenJTextField(&mut self) -> Option<Rc<RefCell<JTextField>>> {
        return self.minGreenJTextField.clone();
    }
    

    pub fn setMinGreenJTextField(&mut self, mut minGreenJTextField: Option<Rc<RefCell<JTextField>>>) {
        self.minGreenJTextField = self.minGreenJTextField.clone();
    }
    

    pub fn getMinRedJTextField(&mut self) -> Option<Rc<RefCell<JTextField>>> {
        return self.minRedJTextField.clone();
    }
    

    pub fn setMinRedJTextField(&mut self, mut minRedJTextField: Option<Rc<RefCell<JTextField>>>) {
        self.minRedJTextField = self.minRedJTextField.clone();
    }
}
impl std::ops::Deref for ImageToolJFrame {
    type Target = JFrame;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrame {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous1 {
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}

// impl Comparator for ImageToolJFrameAnonymous1 with the methods of the trait

impl ImageToolJFrameAnonymous1 {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn compare(&mut self, mut file1: Option<Rc<RefCell<File>>>, mut file2: Option<Rc<RefCell<File>>>) -> i32 {
            let mut fileNameIndexValue1: i32 = { let java_arguments = (jcall!(file1).getName(),); self.extractIndexNumberIfAnyFromFileName(java_arguments.0) };
            let mut fileNameIndexValue2: i32 = { let java_arguments = (jcall!(file2).getName(),); self.extractIndexNumberIfAnyFromFileName(java_arguments.0) };
            return fileNameIndexValue1 - fileNameIndexValue2;
        }
        

        pub fn extractIndexNumberIfAnyFromFileName(&mut self, mut name: String) -> i32 {
            let mut i: i32 = 0;
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut start: i32 = name.rfind('_').map(|index| index as i32).unwrap_or(-1) + 1;
                let mut end: i32 = name.rfind('.').map(|index| index as i32).unwrap_or(-1);
                let mut number: String = name[(start) as usize..(end) as usize].to_string();
                i = { let java_value = (number.clone().parse::<i32>().unwrap()).clone(); java_value };
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                i = 0;
                }
            }
            return i.clone();
        }
}

pub struct ImageToolJFrameAnonymous2 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous2 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).createIconsJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous2 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous2 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous3 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous3 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).canvasImagesJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous3 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous3 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous4 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous4 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).scaleImagesJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous4 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous4 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous5 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous5 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).mirrorJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous5 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous5 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous6 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous6 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).createStripImageJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous6 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous6 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous7 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous7 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).generateRotationMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous7 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous7 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous8 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous8 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).generateSpriteSplitterMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous8 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous8 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous9 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous9 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).generateRotationSpriteJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous9 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous9 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous10 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous10 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).generateMirrorSpriteMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous10 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous10 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous11 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous11 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).analyzeJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous11 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous11 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous12 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous12 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).processingJMenuActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous12 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous12 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous13 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous13 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).openImageJMenuItemActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous13 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous13 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous14 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous14 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).fileJMenuActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous14 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous14 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



pub struct ImageToolJFrameAnonymous15 {
    pub base: ActionListener,
    pub jouter: *mut ImageToolJFrame,
    pub jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>,
}


impl ImageToolJFrameAnonymous15 {

    pub fn new_struct(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Self {
        let mut this = Self {
            base: ActionListener::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut ImageToolJFrame, jouter_rc: Option<Rc<RefCell<ImageToolJFrame>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn actionPerformed(&mut self, mut evt: Option<Rc<RefCell<ActionEvent>>>) {
            (unsafe { &mut *self.jouter }).okJButtonActionPerformed(evt.clone());
        }
}
impl std::ops::Deref for ImageToolJFrameAnonymous15 {
    type Target = ActionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ImageToolJFrameAnonymous15 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}



