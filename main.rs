use communication::Message;
use robolab_bot_base::communication::CommunicationTrait;
use robolab_bot_base::movement::MovementTrait;
use robolab_bot_base::planet::Direction;
use robolab_bot_base::planet::PlanetTrait;
use robolab_bot_base::setup;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::time::Duration;

use std::collections::BinaryHeap;

extern crate communication;
extern crate movement;
extern crate planet;

//Allgemeine Funktionen die wir brauchen
//(Wird später in eine getrennte Datei / getrennten Ordner geschoben)

pub fn int_to_dir(val: i32) -> Direction {
    match val {
        0 | 360 => Direction::North,
        90 => Direction::East,
        180 => Direction::South,
        270 => Direction::West,
        _ => Direction::North,
    }
}

pub fn dir_to_int(val: Direction) -> i32 {
    match val {
        Direction::North => 0,
        Direction::East => 90,
        Direction::South => 180,
        Direction::West => 270,
    }
}

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut targetMode = false;
    let sackgasse = false;
    //Initialisieren Daten
    setup::init_logging_with_level("info");
    setup::write_pidfile();

    //Initialiseren Comms
    let mut pla = planet::Planet::new();
    let mut com = communication::Communication::new(
        "mothership.inf.tu-dresden.de",
        8883,
        "114",
        "9VZpU9omeL",
    );


    //

    println!("Blickwinkel initial auf Norden setzen");
    let mut mov = movement::Movement::new();
    mov.set_orientation(Direction::North);

    //Odometrie hier löschen

    println!("Fahre zum ersten Knoten");
    let flasche = mov.follow_line();

    println!("Sende ready Nachricht");
    let ready_msg = com.robot_ready_for_exploration("114", Duration::from_secs(3))?;
    let (planet_name, mut old_x, mut old_y, mut old_direction) = match ready_msg {
        Message::Planet {
            planet_name,
            start_x,
            start_y,
            start_orientation,
        } => (planet_name, start_x, start_y, start_orientation),
        _ => return Err("Expected Planet message".into()),
    };
    println!("Set orientation");
    mov.set_orientation(int_to_dir(old_direction));

    let topic = format!(
        "{}{}{}",
        "planet/".to_owned(),
        planet_name.clone(),
        "/114".to_owned(),
    );
     _=com.subscribe(&topic);


    println!("Odometrie Sachen");
    let mut old_target: Option<(i32, i32)> = None;
    let mut pathsToExplore: HashMap<((i32, i32), bool), (Vec<(Direction, bool)>)> = HashMap::new();
    let mut measured_end_x = 0;
    let mut measured_end_y = 0;
    let mut measured_end_direction = 0;
    let mut measured_status = "free";
    let mut iter = 0;
    let mut a = 0;

    //dummy values that we need so that this compiles. These have no relevance, they will be overwritten
    let mut corrected_end_x = 0;
    let mut corrected_end_y = 0;
    let mut corr_dir_back = 0;
    let mut backDir = 0;
    //add path select force
    let mut found_paths: [Option<Direction>; 4] = [None, None, None, None];

    loop {
        while let Ok(msg) = com.receive_message(Duration::from_millis(3000)) {
            match msg.clone() {
                Message::Target { target_x, target_y } => {
                    println!("Neues Target empfangen: ({}, {})", target_x, target_y);
                    old_target = Some((target_x, target_y))
                }
                Message::Done { message } => {
                    println!("Server meldet Done: {}", message);
                    break;
                }
                Message::PathUnveiled {
                    start_x,
                    start_y,
                    start_direction,
                    end_x,
                    end_y,
                    path_status,
                    end_direction,
                    path_weight,
                    ..
                } => {
                    //add unveiled path - add to an existing Node (add from one end)

                    println!("füge unveiled Paths hinzu... {:?}", msg.clone());
                    //nur gescannten
                    if let Some(innerVec) =
                        pathsToExplore.clone().get_mut(&((start_x, start_y), true))
                    {
                        let indexOfUnveiled = innerVec
                            .iter()
                            .position(|(innerDir, _)| *innerDir == int_to_dir(start_direction));
                        if let Some(trueIndex) = indexOfUnveiled {
                            println!(
                                "Adding forward path from {start_x}, {start_y} nach {start_direction}"
                            );
                            innerVec[trueIndex].1 = true;
                        }
                    } else if (pathsToExplore
                        .clone()
                        .get_mut(&((start_x, start_y), false))
                        .is_none()
                        == true)
                    {
                        //unveiled paths to unscanned - add a parsing vector to ensure
                        println!(
                            "Inserting forward path from {start_x}, {start_y} nach {start_direction}"
                        );
                        pathsToExplore.insert(
                            ((start_x, start_y), false),
                            vec![(int_to_dir(start_direction), true)],
                        );
                    } else {
                        if let Some(innerVec) = pathsToExplore.get_mut(&((start_x, start_y), false))
                        {
                            if innerVec.contains(&(int_to_dir(start_direction), true)) == false {
                                innerVec.push((int_to_dir(start_direction), true));
                            }
                        }
                    }
                    //add unveiled path from second end
                    if let Some(innerVec) = pathsToExplore.get_mut(&((end_x, end_y), true)) {
                        let indexOfUnveiled = innerVec
                            .iter()
                            .position(|(innerDir, _)| *innerDir == int_to_dir(end_direction));
                        if let Some(trueIndex) = indexOfUnveiled {
                            println!("Adding back path from {end_x}, {end_y} nach {end_direction}");
                            innerVec[trueIndex].1 = true;
                        }
                    } else if (pathsToExplore
                        .clone()
                        .get_mut(&((start_x, start_y), false))
                        .is_none()
                        == true)
                    {
                        println!("Adding back path from {end_x}, {end_y} nach {end_direction}");
                        pathsToExplore.insert(
                            ((end_x, end_y), false),
                            vec![(int_to_dir(end_direction), true)],
                        );
                    } else {
                        if let Some(innerVec) = pathsToExplore.get_mut(&((end_x, end_y), false)) {
                            if innerVec.contains(&(int_to_dir(end_direction), true)) == false {
                                innerVec.push((int_to_dir(end_direction), true));
                            }
                        }
                    }

                    println!(
                        "Path Unveiled: Von ({},{}) Dir {} nach ({},{}) Status: {}",
                        start_x, start_y, start_direction, end_x, end_y, path_status
                    );
                    if path_weight > 0 {
                        pla.add_path(
                            ((start_x, start_y), int_to_dir(start_direction)),
                            ((end_x, end_y), int_to_dir(end_direction)),
                            path_weight,
                        );
                    }
                }
                Message::Path {
                    start_x,
                    start_y,
                    start_direction,
                    end_x,
                    end_y,
                    path_status,
                    end_direction,
                    path_weight,
                } => {
                    println!(
                        "Pfad Info: Weg von ({},{}) Dir {} nach ({},{}) ist {}",
                        start_x, start_y, start_direction, end_x, end_y, path_status
                    );
                }
                Message::Notice { message } => {
                    println!("Server Nachricht: {}", message);
                }
                _ => {
                    println!("Andere Nachricht empfangen: {:?}", msg);
                }
            }
        }
        let mut unDrivenPaths = 0;
        //check if target reached
        if let Some((target_x, target_y)) = old_target {
            if let Some((target_x, target_y)) = old_target {
                if old_x == target_x && old_y == target_y {
                    com.target_reached("114", "Ziel erreicht", Duration::from_secs(3))?;
                    break;
                }
                if let Some(shortestPathToTarget) =
                    pla.shortest_path((old_x, old_y), (target_x, target_y))
                {
                    println!(
                        "NYT! FOUND SHORTEST PATH TO TARGET. GOING THERE, {shortestPathToTarget:?}"
                    );

                    old_direction = dir_to_int(shortestPathToTarget[0].1);
                    targetMode = true;
                } else {
                    targetMode = false;
                }
            }
        }

        println!(
            "--- Aktuelle Position: ({}, {}) | Blickrichtung: {} ---",
            old_x, old_y, old_direction
        );

        println!("Knoten scannen");
        if pathsToExplore.get(&((old_x, old_y), true)).is_some() == false {
            found_paths = mov.scan_nodes();
        } else {
            println!("ich kenne den knoten schon"); //
        }

        //Set scanned false to true
        if let Some(existsAlready) = pathsToExplore.clone().get_mut(&((old_x, old_y), false)) {
            pathsToExplore.remove(&((old_x, old_y), false));
            pathsToExplore.insert(((old_x, old_y), true), existsAlready.clone());
        }

        //Pfad hinzufugen
        found_paths
            .iter()
            .map(|scannedDirs| {
                //how to ignore if true or not entry hashmap? --> we assume the node we are at IS scanned
                if let Some(existingDirs) = pathsToExplore.get_mut(&((old_x, old_y), true)) {
                    existingDirs
                        .clone()
                        .iter()
                        .map(|oldDirs| {
                            if scannedDirs.is_some() {
                                //oldDirs.0 is the Dir we visited, oldDirs.1 shows whether we have visited
                                //the node or not
                                if oldDirs.0 != scannedDirs.unwrap()
                                    && (existingDirs.contains(&(scannedDirs.unwrap(), false))
                                        || existingDirs.contains(&(scannedDirs.unwrap(), true)))
                                        == false
                                {
                                    println!("{oldDirs:?},{scannedDirs:?}");
                                    existingDirs.push((scannedDirs.unwrap(), false));
                                }
                            };
                        })
                        .collect::<Vec<_>>();
                } else {
                    if scannedDirs.is_some() {
                        pathsToExplore
                            .insert(((old_x, old_y), true), vec![(scannedDirs.unwrap(), false)]);
                    };
                    //neuer Pfad addieren
                    //we add found_paths
                    use robolab_bot_base::movement::OdometryData;
                };
            })
            .collect::<Vec<_>>();

        println!("Paths that are unexplored, just added paths {pathsToExplore:?}");
        //Entfernen Ankunft (0)
        if iter == 0 {
            if let Some(pathsy) = pathsToExplore.get_mut(&((old_x, old_y), true)) {
                let beginning_backwards_pos = pathsy
                    .iter()
                    .position(|&x| x.0 == int_to_dir((old_direction + 180) % 360));
                // pathsy[beginning_backwards_pos.unwrap()].1 = true;
                if let Some(innerBack) = beginning_backwards_pos {
                    pathsy[innerBack].1 = true;

                    println!("Deleting backwards path {old_direction:?} {innerBack:?}");
                }
                //HARDCODED FIX!!!
            }
        }

        //Deleting Back
        if iter > 0 && flasche.is_some() {
            println!("DELETING BACK {old_x}, {old_y}, fordir {backDir} {iter}");
            if let Some(inner) = pathsToExplore.get_mut(&((old_x, old_y), true)) {
                let mut index = inner
                    .iter()
                    .position(|&entry| entry.0 == int_to_dir(backDir));
                println!("Deleting Back {index:?}");
                if index.is_some() == true {
                    inner[index.unwrap()].1 = true;
                    println!("The inner {:?}", inner[index.unwrap()]);
                }
            } else {
                pathsToExplore.insert(((old_x, old_y), true), vec![(int_to_dir(backDir), true)]);
            }
        }

        //eq. check (after delete back)
        let _ = pathsToExplore
            .get_mut(&((old_x, old_y), true))
            .unwrap()
            .iter()
            .map(|entry| {
                let _ = entry;
                if entry.1 == false {
                    unDrivenPaths += 1;
                    println!("pipisa {entry:?}");
                }
            })
            .collect::<Vec<_>>();

        println!("Equivalency Check {unDrivenPaths},{a}");
        let mut trueBack = Direction::South;

        println!("Roboter fährt wieder");

        //Intelligentes erkunden STARTS HERE
        //We check against 3 states we can change between - following unexplored paths,
        //backtracking to an "interesting node" w shortest distance (djikstra check) (unexplored ways OR unscanned nodes)
        //OR go to target

        //Djikstra condition --we ARE the mothership
        if unDrivenPaths == 0
            && pathsToExplore.is_empty() == false
            && targetMode == false
            && pathsToExplore.get(&((old_x, old_y), false)).is_some() == false
        {
            println!("HUOMIO! DJISKTRA VITTU!");
            let mut allShortestPaths = BinaryHeap::new();
            let NodesOfFalse: Vec<((i32, i32), bool)> = pathsToExplore
                .keys()
                .filter_map(|&innerKey| {
                    if innerKey.1 == false {
                        return Some(innerKey);
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let mut NodesOfFalse: Vec<((i32, i32), bool)> = pathsToExplore
                .keys()
                .filter_map(|&innerKey| {
                    if innerKey.1 == false {
                        println!(
                            "there is an interesting {:?} with an unscanned node",
                            innerKey.0
                        );
                        return Some(innerKey);
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let mut amountOfFalsePaths = 0;
            pathsToExplore
                .clone()
                .into_iter()
                .filter_map(|(point, outGoingPaths)| {
                    outGoingPaths
                        .iter()
                        .map(|(_, dirs)| {
                            if *dirs == false {
                                println!("the false path {point:?} {outGoingPaths:?}");
                                amountOfFalsePaths += 1;
                            }
                        })
                        .collect::<Vec<_>>();
                    if amountOfFalsePaths > 0 {
                        NodesOfFalse.push(point);
                        return Some(point.0);
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            let mut secondIter = 0;
            //we call Djikstra on each point to see if its reachable. We then push it to a binaryheap and pop the last element.
            //here is the condition for the loop: If some, then go
            if NodesOfFalse.clone().is_empty() == false {
                for i in &NodesOfFalse {
                    println!("Node hinzugefügt in Djikstra {i:?},  test {:?}", NodesOfFalse.is_empty());
                    if NodesOfFalse.is_empty() == false {
                        let mut shortestPathToSomeNode = pla.Djikstra((old_x, old_y), i.0);
                        println!("shortestpathtosome 1{shortestPathToSomeNode:?}");
                        if shortestPathToSomeNode.0.is_some() {
                            println!("shortestpathtosome 2 {shortestPathToSomeNode:?}");
                            allShortestPaths.push((
                                Reverse(shortestPathToSomeNode.1),
                                (shortestPathToSomeNode
                                    .clone()
                                    .0
                                    .unwrap()
                                    .into_iter()
                                    .map(|(entry, dir)| {
                                        let newDir = dir_to_int(dir);
                                        (entry, newDir)
                                    })
                                    .collect::<Vec<_>>()),
                            ));
                        }
                    }
                }
            } else {
                println!("Predecessor {NodesOfFalse:?} keine ungeskannte knoten");
            }
            println!("Djikstra options {allShortestPaths:?}");
            let pathTaken = allShortestPaths.clone().pop().unwrap();

            println!("Djikstra chosen {pathTaken:?}");

            old_direction = pathTaken.1[0].1;
        }

        //Choosing direction

        //check if our direction is corrected by server

        //very important - we choose our direction here (FOR EXPLORING UNEXPLORED PATHS)
        if unDrivenPaths > 0 && pathsToExplore.is_empty() == false && targetMode == false {
            let mut counter = 0;
            let mut amountOfPaths = 1000;
            println!("Startcheck {old_x} {old_y} {old_direction}");
            if let Some(currentOutgoing) = pathsToExplore.get_mut(&((old_x, old_y), true)) {
                amountOfPaths = currentOutgoing.len();
                for i in currentOutgoing.clone() {
                    if i.1 == false {
                        println!("{old_x} {old_y} Suka {i:?}, currently");
                        old_direction = dir_to_int(i.0);
                    } else {
                        counter += 1;
                    }
                }
            };

            //richtung bestimmt. Berichte dem Mutterschiff
        }

        //(Sackgasse bullshit that doesnt belong anyhwere really... ALARM! What the fuck to do with SACKGASSE? Reorganze ts
        //  println!("{}{}", counter, amountOfPaths);
        /*  if counter == amountOfPaths && counter == 1 {
            old_direction =
                dir_to_int(pathsToExplore.get_mut(&((old_x, old_y), true)).unwrap()[0].0);

            println!(
                "Edge case at (sackgasse?) {old_x} {old_y}, we are forced to go {old_direction}"
            );
        }*/

        //send path
        //In case of normal (unwent ways) just go about
        //in case of DJIKSTRA - we break away from DJIKSTRAS condition!
        println!("Korrektur des Server");
        let path_select_result = com.path_select(
            &planet_name,
            "114",
            old_x,
            old_y,
            old_direction,
            Duration::from_secs(3),
        );

        //update direction -- HERE path select?

        //Djikstra:: Check if we are forced to turn (which already means there is a new path we didnt go to - you dont need to write anything)
        //unDrivenPaths implied to be more than 0 (path select forces to go only to UNDRIVEN paths - ergo no djiktrsa)
        old_direction = match path_select_result {
            Ok(Message::PathSelect { start_direction }) => {
                play_beep(800, 500);
                println!(
                    "Server hat Richtung bestätigt/angepasst: {}",
                    start_direction
                );
                // if exploring - do nothing
                //if reaching target - reroute the route (at path block set bath to explore)
                start_direction
            }
            Err(e) => {
                play_beep(800, 500);
                println!(
                    "Server antwortet nicht ({:?}). Fahre stur in Richtung {} weiter!",
                    e, 0
                );
                old_direction
            }
            _ => {
                play_beep(800, 500);
                println!(
                    "Unerwartete Nachricht vom Server. Nutze Wunschrichtung: {}",
                    0
                );
                old_direction
            }
        };
        let path_report_result = com.robot_send_path(
            &planet_name,
            "114",
            old_x,
            old_y,
            old_direction,
            measured_end_x,         //
            measured_end_y,         //
            measured_end_direction, //
            "free",
            &mut pla,
            Duration::from_secs(3),
        );
        match path_report_result {
            Ok(reply) => {
                if let Message::Path {
                    end_x,
                    end_y,
                    end_direction,
                    path_weight: weight,
                    ..
                } = reply
                {
                    corrected_end_x = end_x;
                    corrected_end_y = end_y;
                    corr_dir_back = end_direction;

                    if weight > 0 {
                        pla.add_path(
                            ((old_x, old_y), int_to_dir(old_direction)),
                            (
                                (corrected_end_x, corrected_end_y),
                                int_to_dir(corr_dir_back),
                            ),
                            weight,
                        );
                    }
                    println!("Würde orientieren {old_direction}");
                    println!(
                        "Neuer Knoten bestätigt: ({}, {})",
                        corrected_end_x, corrected_end_y
                    );
                }
            }
            Err(e) => {
                println!("Server-Fehler oder Timeout: {:?}", e);
            }
        }
        println!("Alingnen nach {old_direction}");
        mov.align_without_scan(int_to_dir(old_direction)); //
        let flasche = mov.follow_line();

        if let Some(data) = &flasche {
            let (dx, dy, angle) = mov.calculate_offset(data);

            measured_end_x = old_x + dx;
            measured_end_y = old_y + dy;

            measured_end_direction = match angle {
                315..=360 | 0..=44 => 0,
                45..=134 => 90,
                135..=224 => 180,
                225..=314 => 270,
                _ => 0,
            };

            println!("ODOMETRIE -> dx: {}, dy: {}, angle: {}", dx, dy, angle);
            println!(
                "ODOMETRIE -> neue geschätzte Position: ({}, {}) Richtung: {}",
                measured_end_x, measured_end_y, measured_end_direction
            );
        }

        println!(
            "SERVER COMMUNICATION {old_x}{old_y} {old_direction}|| {corrected_end_x} {corrected_end_y} {corr_dir_back}"
        );
        println!("Karte aktualisieren");

        //Einfahrt entfernen

        println!(
            "DELETING FORWARD {old_x}, {old_y}, REAL {old_direction:?} fordir {old_direction} newdir? {corr_dir_back}"
        );
        if let Some(inner) = pathsToExplore.get_mut(&((old_x, old_y), true)) {
            let mut index = inner
                .iter()
                .position(|&entry| entry.0 == int_to_dir(old_direction));
            if index.is_some() == true {
                inner[index.unwrap()].1 = true;
            }
            //check if vec is empty - if so, we remove the point from hashmap
            if inner.is_empty() == true {
                println!("VECTOR EMPTY! EMPTYING {old_x},{old_y}");
            }
        };

        println!("Paths that are unexplored, just removed paths {pathsToExplore:?}");

        //next step taken
        old_x = corrected_end_x;
        old_y = corrected_end_y;

        println!("SHABOOM {:?}", pla.paths);
        iter += 1;
        backDir = corr_dir_back;

        old_direction = (corr_dir_back + 180) % 360;
        found_paths = [None, None, None, None];

        println!("Endchange {old_x} {old_y} {old_direction}");
        mov.set_orientation(int_to_dir(old_direction));
        println!("Wir orientieren uns nach {old_direction:?}");
    }
    println!("EXPLORATION COMPLETE, HAT NUR 10 STUNDEN GEDAUERT ");
    play_success_melody();
    com.exploration_completed(
        "114",
        "Planeten erfolgreich kartografiert",
        Duration::from_secs(3),
    )?;
    Ok(())
}

//Alle gefahrene wegey wurden befahren. Jetzt muessen wir den naechsten "interessanten Knoten" finden und zu ihm fahren
fn next_node_search() {}

/*
fn main(){
    let mut planet = planet::Planet::new();

    planet.add_path(((5, 0), Direction::North), ((5, 1), Direction::South), 2);


    planet.add_path(((5, 1), Direction::West), ((4, 0), Direction::North), 4);
    planet.add_path(((5, 1), Direction::East), ((6, 0), Direction::North), 4);
    planet.add_path(((5, 1), Direction::North), ((5, 2), Direction::South), 2);

    planet.add_path(((5, 2), Direction::East), ((6, 3), Direction::South), 4);
    planet.add_path(((5, 2), Direction::West), ((5, 3), Direction::South), 7);

    planet.add_path(((5, 3), Direction::East), ((6, 3), Direction::West), 2);

    //warning - dont add?
   // planet.add_path(((5, 3), Direction::West), ((6, 3), Direction::West), -1);


    planet.add_path(((6, 3), Direction::North), ((6, 4), Direction::South), 2);

    planet.shortest_path((6,3),(6,0));

} */

pub fn play_beep(freq: i32, duration_ms: i32) {
    use std::process::Command;
    let _ = Command::new("beep")
        .arg("-f")
        .arg(freq.to_string())
        .arg("-l")
        .arg(duration_ms.to_string())
        .spawn();
}

pub fn play_success_melody() {
    use std::process::Command;
    let _ = Command::new("beep")
        .arg("-f")
        .arg("440")
        .arg("-l")
        .arg("100")
        .arg("-n") // Trenner für neuen Ton
        .arg("-f")
        .arg("554")
        .arg("-l")
        .arg("100")
        .arg("-n")
        .arg("-f")
        .arg("659")
        .arg("-l")
        .arg("200")
        .spawn();
}
